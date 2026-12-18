// Copyright © SixtyFPS GmbH <info@slint.dev>
// SPDX-License-Identifier: GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-4.0

use objc2::rc::Retained;

/// Installs an application delegate, unless one is already set.
/// It keeps macOS from localizing the keyboard shortcuts declared in Slint,
/// and makes a native Quit return from the Slint event loop instead of ending the process.
pub(crate) fn install_application_delegate() {
    use objc2::runtime::{NSObject, ProtocolObject};
    use objc2::{MainThreadMarker, MainThreadOnly, define_class, msg_send};
    use objc2_app_kit::{NSApplication, NSApplicationDelegate, NSApplicationTerminateReply};
    use objc2_foundation::{NSAppleEventManager, NSObjectProtocol};

    define_class!(
        #[unsafe(super(NSObject))]
        #[thread_kind = MainThreadOnly]
        #[name = "SlintApplicationDelegate"]
        struct ApplicationDelegate;

        unsafe impl NSObjectProtocol for ApplicationDelegate {}

        unsafe impl NSApplicationDelegate for ApplicationDelegate {
            #[unsafe(method(applicationShouldAutomaticallyLocalizeKeyEquivalents:))]
            fn should_localize_key_equivalents(&self, _application: &NSApplication) -> bool {
                false
            }

            #[unsafe(method(applicationShouldTerminate:))]
            fn should_terminate(&self, application: &NSApplication) -> NSApplicationTerminateReply {
                let current_event =
                    NSAppleEventManager::sharedAppleEventManager().currentAppleEvent();
                if application.isRunning()
                    && !is_session_termination(current_event.as_deref())
                    && i_slint_core::api::quit_event_loop().is_ok()
                {
                    NSApplicationTerminateReply::TerminateCancel
                } else {
                    NSApplicationTerminateReply::TerminateNow
                }
            }
        }
    );

    let Some(mtm) = MainThreadMarker::new() else { return };
    let application = NSApplication::sharedApplication(mtm);
    if application.delegate().is_some() {
        return;
    }
    let delegate: Retained<ApplicationDelegate> =
        unsafe { msg_send![ApplicationDelegate::alloc(mtm), init] };
    application.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
    // `NSApplication` doesn't retain its delegate.
    std::mem::forget(delegate);
}

fn is_session_termination(event: Option<&objc2_foundation::NSAppleEventDescriptor>) -> bool {
    use objc2_core_services::{
        kAELogOut, kAEQuitApplication, kAEQuitReason, kAEReallyLogOut, kAERestart, kAEShutDown,
        kCoreEventClass,
    };

    let Some(event) = event else { return false };
    if event.eventClass() != kCoreEventClass || event.eventID() != kAEQuitApplication {
        return false;
    }
    // Canceling a session's Quit event also cancels logout or shutdown.
    event.paramDescriptorForKeyword(kAEQuitReason).is_some_and(|reason| {
        [kAELogOut, kAEReallyLogOut, kAERestart, kAEShutDown].contains(&reason.enumCodeValue())
    })
}

#[cfg(test)]
mod tests {
    use super::is_session_termination;
    use objc2::rc::Retained;
    use objc2_core_services::{
        kAELogOut, kAEQuitAll, kAEQuitApplication, kAEQuitReason, kAEReallyLogOut, kAERestart,
        kAEShutDown, kCoreEventClass,
    };
    use objc2_foundation::NSAppleEventDescriptor;

    fn quit_event(reason: Option<u32>) -> Retained<NSAppleEventDescriptor> {
        let event = NSAppleEventDescriptor::appleEventWithEventClass_eventID_targetDescriptor_returnID_transactionID(
            kCoreEventClass, kAEQuitApplication, None, -1, 0,
        );
        if let Some(reason) = reason {
            event.setParamDescriptor_forKeyword(
                &NSAppleEventDescriptor::descriptorWithEnumCode(reason),
                kAEQuitReason,
            );
        }
        event
    }

    #[test]
    fn session_quit_preserves_system_termination() {
        for reason in [kAELogOut, kAEReallyLogOut, kAERestart, kAEShutDown] {
            assert!(is_session_termination(Some(&quit_event(Some(reason)))));
        }
    }

    #[test]
    fn ordinary_quit_returns_to_the_event_loop() {
        assert!(!is_session_termination(None));
        for reason in [None, Some(kAEQuitAll), Some(u32::from_be_bytes(*b"test"))] {
            assert!(!is_session_termination(Some(&quit_event(reason))));
        }
        for (class, id) in [
            (u32::from_be_bytes(*b"test"), kAEQuitApplication),
            (kCoreEventClass, u32::from_be_bytes(*b"test")),
        ] {
            let event = NSAppleEventDescriptor::appleEventWithEventClass_eventID_targetDescriptor_returnID_transactionID(class, id, None, -1, 0);
            event.setParamDescriptor_forKeyword(
                &NSAppleEventDescriptor::descriptorWithEnumCode(kAEShutDown),
                kAEQuitReason,
            );
            assert!(!is_session_termination(Some(&event)));
        }
    }
}
