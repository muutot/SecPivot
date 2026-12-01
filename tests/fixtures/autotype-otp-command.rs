//! Complete production command; all windows, replay and vault boundaries synthetic.
#![allow(dead_code)]
use std::sync::{Mutex, OnceLock};

#[derive(Default)]
struct Controls {
    admission_failure: bool,
    cancelled_before: bool,
    cancelled_after: bool,
    preparation_failure: bool,
    missing_window: bool,
    minimize_failure: bool,
    replay_failure: bool,
    events: Vec<&'static str>,
    bound_revision: Option<u64>,
}
fn controls() -> &'static Mutex<Controls> {
    static STATE: OnceLock<Mutex<Controls>> = OnceLock::new();
    STATE.get_or_init(|| Mutex::new(Controls::default()))
}

mod tauri {
    pub struct AppHandle;
    pub struct WebviewWindow;
    pub trait Manager {
        fn get_webview_window(&self, label: &str) -> Option<WebviewWindow>;
    }
    impl Manager for AppHandle {
        fn get_webview_window(&self, label: &str) -> Option<WebviewWindow> {
            assert_eq!(label, "main");
            let mut state = super::controls().lock().unwrap();
            state.events.push("window");
            (!state.missing_window).then_some(WebviewWindow)
        }
    }
    impl WebviewWindow {
        pub fn minimize(&self) -> Result<(), ()> {
            let mut state = super::controls().lock().unwrap();
            state.events.push("minimize");
            if state.minimize_failure {
                Err(())
            } else {
                Ok(())
            }
        }
    }
    pub struct State<'a, T>(&'a T);
    impl<'a, T> State<'a, T> {
        pub fn new(value: &'a T) -> Self {
            Self(value)
        }
        pub fn inner(&self) -> &T {
            self.0
        }
    }
}

mod platform {
    pub mod autotype {
        pub struct AutotypeContext {
            pub password: String,
            pub password_reference_used: bool,
        }
        pub struct ReplaySession {
            prepared: bool,
        }
        impl ReplaySession {
            pub fn new(_: &crate::tauri::AppHandle) -> Result<Self, ()> {
                let mut state = crate::controls().lock().unwrap();
                state.events.push("admission");
                if state.admission_failure {
                    Err(())
                } else {
                    Ok(Self { prepared: false })
                }
            }
            pub fn is_current(&self) -> bool {
                let state = crate::controls().lock().unwrap();
                !(if self.prepared {
                    state.cancelled_after
                } else {
                    state.cancelled_before
                })
            }
            pub fn prepare_window(
                &mut self,
                window: &crate::tauri::WebviewWindow,
            ) -> Result<(), ()> {
                if !self.is_current() {
                    return Err(());
                }
                window.minimize()
            }
            pub fn bind_source(&mut self, revision: u64) {
                let mut state = crate::controls().lock().unwrap();
                state.events.push("bind");
                state.bound_revision = Some(revision);
                self.prepared = true;
            }
        }
        pub fn run_sequence_admitted(
            sequence: &str,
            context: &AutotypeContext,
            _: ReplaySession,
            guard: impl Fn() -> bool,
        ) -> Result<(), ()> {
            assert_eq!(sequence, "{PASSWORD}");
            assert_eq!(context.password, "synthetic-code");
            assert!(guard());
            let mut state = crate::controls().lock().unwrap();
            state.events.push("replay");
            if state.replay_failure {
                Err(())
            } else {
                Ok(())
            }
        }
    }
}

mod vault {
    use super::platform::autotype::AutotypeContext;
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum AutoTypeOtpKind {
        Hotp,
        Totp,
    }
    #[derive(Debug, PartialEq, Eq)]
    pub enum AutoTypeOtpStatus {
        Completed,
        Cancelled,
        Failed,
    }
    #[derive(Debug, PartialEq, Eq)]
    pub struct VaultState {
        pub revision: u64,
        pub dirty: bool,
    }
    pub struct AutoTypeOtpResult {
        pub state: Option<VaultState>,
        pub status: AutoTypeOtpStatus,
    }
    pub struct VaultSessions;
    pub struct VaultSession {
        pub revision: u64,
        pub consumed: u32,
    }
    impl VaultSession {
        pub fn autotype_origin(&self) -> u64 {
            self.revision
        }
        pub fn prepare_otp_autotype(
            &mut self,
            uuid: &str,
            kind: AutoTypeOtpKind,
        ) -> Result<(AutotypeContext, Option<VaultState>), String> {
            assert_eq!(uuid, "synthetic-entry");
            let mut state = super::controls().lock().unwrap();
            state.events.push("prepare");
            if state.preparation_failure {
                return Err("synthetic refusal".into());
            }
            let result = if kind == AutoTypeOtpKind::Hotp {
                self.revision += 1;
                self.consumed += 1;
                Some(VaultState {
                    revision: self.revision,
                    dirty: true,
                })
            } else {
                None
            };
            Ok((
                AutotypeContext {
                    password: "synthetic-code".into(),
                    password_reference_used: false,
                },
                result,
            ))
        }
    }
}

mod commands {
    pub fn with_vault_session<T>(
        _: &crate::vault::VaultSessions,
        session: &std::sync::Mutex<crate::vault::VaultSession>,
        owner: Option<&str>,
        action: impl FnOnce(&mut crate::vault::VaultSession) -> Result<T, String>,
    ) -> Result<T, String> {
        assert_eq!(owner, Some("synthetic-owner"));
        action(&mut session.lock().unwrap())
    }
    pub mod otp {
        // PRODUCTION_COMMAND
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vault::{AutoTypeOtpKind as Kind, AutoTypeOtpStatus as Status};
    fn run(
        options: Controls,
        kind: Kind,
    ) -> (
        Result<vault::AutoTypeOtpResult, String>,
        vault::VaultSession,
    ) {
        *controls().lock().unwrap() = options;
        let session = Mutex::new(vault::VaultSession {
            revision: 10,
            consumed: 0,
        });
        let result = commands::otp::auto_type_otp(
            tauri::AppHandle,
            tauri::State::new(&vault::VaultSessions),
            tauri::State::new(&session),
            "synthetic-owner".into(),
            "synthetic-entry".into(),
            kind,
        );
        (result, session.into_inner().unwrap())
    }
    #[test]
    fn admission_and_precancel_refuse_before_any_preparation() {
        for options in [
            Controls {
                admission_failure: true,
                ..Default::default()
            },
            Controls {
                cancelled_before: true,
                ..Default::default()
            },
        ] {
            let (result, session) = run(options, Kind::Hotp);
            assert!(result.is_err());
            assert_eq!(session.consumed, 0);
            assert_eq!(controls().lock().unwrap().events, ["admission"]);
        }
    }
    #[test]
    fn preparation_refusal_returns_no_consumed_state_and_no_window_activity() {
        let (result, session) = run(
            Controls {
                preparation_failure: true,
                ..Default::default()
            },
            Kind::Hotp,
        );
        assert!(result.is_err());
        assert_eq!(session.consumed, 0);
        assert_eq!(controls().lock().unwrap().events, ["admission", "prepare"]);
    }
    #[test]
    fn hotp_consumption_survives_cancel_missing_window_minimize_and_replay_failure() {
        for (options, expected) in [
            (Controls::default(), Status::Completed),
            (
                Controls {
                    cancelled_after: true,
                    ..Default::default()
                },
                Status::Cancelled,
            ),
            (
                Controls {
                    missing_window: true,
                    ..Default::default()
                },
                Status::Failed,
            ),
            (
                Controls {
                    minimize_failure: true,
                    ..Default::default()
                },
                Status::Failed,
            ),
            (
                Controls {
                    replay_failure: true,
                    ..Default::default()
                },
                Status::Failed,
            ),
        ] {
            let (result, session) = run(options, Kind::Hotp);
            let result = result.unwrap();
            assert_eq!(result.status, expected);
            assert_eq!(
                result.state,
                Some(vault::VaultState {
                    revision: 11,
                    dirty: true
                })
            );
            assert_eq!(session.consumed, 1);
            assert_eq!(controls().lock().unwrap().bound_revision, Some(11));
        }
    }
    #[test]
    fn totp_status_paths_never_consume_or_publish_mutation() {
        for options in [
            Controls::default(),
            Controls {
                cancelled_after: true,
                ..Default::default()
            },
            Controls {
                missing_window: true,
                ..Default::default()
            },
            Controls {
                minimize_failure: true,
                ..Default::default()
            },
            Controls {
                replay_failure: true,
                ..Default::default()
            },
        ] {
            let (result, session) = run(options, Kind::Totp);
            assert!(result.unwrap().state.is_none());
            assert_eq!(session.consumed, 0);
            assert_eq!(controls().lock().unwrap().bound_revision, Some(10));
        }
    }
    #[test]
    fn preparation_binding_and_minimization_order_precedes_replay() {
        run(Controls::default(), Kind::Hotp).0.unwrap();
        assert_eq!(
            controls().lock().unwrap().events,
            [
                "admission",
                "prepare",
                "bind",
                "window",
                "minimize",
                "replay"
            ]
        );
        run(
            Controls {
                minimize_failure: true,
                ..Default::default()
            },
            Kind::Hotp,
        )
        .0
        .unwrap();
        assert_eq!(
            controls().lock().unwrap().events,
            ["admission", "prepare", "bind", "window", "minimize"]
        );
    }
}
