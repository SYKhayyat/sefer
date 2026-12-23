//! One macro that turns a typed command into a registry service.
//!
//! The command function stays where it is, with its types and its tests, and
//! loses only its `#[tauri::command]` attribute. The invocation beside it
//! declares the same parameters once for the JSON adapter and for the
//! generated TypeScript, so the argument names cross the seam from one source
//! rather than from a hand-written copy on each side.
//!
//! Three shapes, matching the three kinds of command in the shell today:
//!
//! * `call:` — takes the window state and answers `Result<T, String>`;
//! * `bare:` — takes no state and answers `Result<T, String>`;
//! * `plain:` — takes no state and answers a value that is already serialisable.
//!
//! The generated module is named `<command>_service` so it cannot collide with
//! the command function beside it, and it holds one `SERVICE` constant that
//! `services::SERVICES` lists by path.

macro_rules! service {
    (
        $module:ident, $name:literal, $family:literal,
        call: $func:ident,
        required { $($r:ident : $rt:ty),* $(,)? }
        optional { $($o:ident : $ot:ty),* $(,)? }
        order { $($ord:ident),* $(,)? }
    ) => {
        pub(crate) mod $module {
            #[allow(unused_imports)]
            use super::*;

            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                $($r: $rt,)*
                $($o: Option<$ot>,)*
            }

            fn call(
                shared: tauri::State<'_, $crate::Shared>,
                body: &str,
            ) -> Result<String, String> {
                #[allow(unused_variables)]
                let a: Args = $crate::services::parse_args(body)?;
                $crate::services::answer(super::$func(shared $(, a.$ord)*))
            }

            pub(crate) const SERVICE: $crate::services::Service = $crate::services::Service {
                name: $name,
                family: $family,
                params: &[
                    $($crate::services::Param {
                        name: stringify!($r),
                        optional: false,
                        rust: stringify!($rt),
                    },)*
                    $($crate::services::Param {
                        name: stringify!($o),
                        optional: true,
                        rust: stringify!($ot),
                    },)*
                ],
                call,
            };
        }
    };
    (
        $module:ident, $name:literal, $family:literal,
        bare: $func:ident,
        required { $($r:ident : $rt:ty),* $(,)? }
        optional { $($o:ident : $ot:ty),* $(,)? }
        order { $($ord:ident),* $(,)? }
    ) => {
        pub(crate) mod $module {
            #[allow(unused_imports)]
            use super::*;

            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                $($r: $rt,)*
                $($o: Option<$ot>,)*
            }

            fn call(
                _shared: tauri::State<'_, $crate::Shared>,
                body: &str,
            ) -> Result<String, String> {
                #[allow(unused_variables)]
                let a: Args = $crate::services::parse_args(body)?;
                $crate::services::answer(super::$func($(a.$ord),*))
            }

            pub(crate) const SERVICE: $crate::services::Service = $crate::services::Service {
                name: $name,
                family: $family,
                params: &[
                    $($crate::services::Param {
                        name: stringify!($r),
                        optional: false,
                        rust: stringify!($rt),
                    },)*
                    $($crate::services::Param {
                        name: stringify!($o),
                        optional: true,
                        rust: stringify!($ot),
                    },)*
                ],
                call,
            };
        }
    };
    (
        $module:ident, $name:literal, $family:literal,
        plain: $func:ident,
        required { $($r:ident : $rt:ty),* $(,)? }
        optional { $($o:ident : $ot:ty),* $(,)? }
        order { $($ord:ident),* $(,)? }
    ) => {
        pub(crate) mod $module {
            #[allow(unused_imports)]
            use super::*;

            #[derive(serde::Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct Args {
                $($r: $rt,)*
                $($o: Option<$ot>,)*
            }

            fn call(
                _shared: tauri::State<'_, $crate::Shared>,
                body: &str,
            ) -> Result<String, String> {
                #[allow(unused_variables)]
                let a: Args = $crate::services::parse_args(body)?;
                $crate::services::write(&super::$func($(a.$ord),*))
            }

            pub(crate) const SERVICE: $crate::services::Service = $crate::services::Service {
                name: $name,
                family: $family,
                params: &[
                    $($crate::services::Param {
                        name: stringify!($r),
                        optional: false,
                        rust: stringify!($rt),
                    },)*
                    $($crate::services::Param {
                        name: stringify!($o),
                        optional: true,
                        rust: stringify!($ot),
                    },)*
                ],
                call,
            };
        }
    };
}
