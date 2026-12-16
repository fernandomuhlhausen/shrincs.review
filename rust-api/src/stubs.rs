//! Placeholders for handlers that are not ported. Each answers 501 and counts as failing in the replay. To port one,
//! delete its line and write a function of the same name in that file.

/// `handler name "what"` for a `Handler`, `command name "what"` for a `Command`; `what` is the TypeScript function.
#[macro_export]
macro_rules! stubs {
    ($($kind:ident $name:ident $what:literal;)*) => { $($crate::stubs!(@ $kind $name $what);)* };
    (@ handler $name:ident $what:literal) => {
        fn $name(_: &$crate::context::Ctx, _: &$crate::http_boundary::TaskRequest) -> $crate::util::Res<$crate::http_boundary::Reply> {
            $crate::util::not_ported($what)
        }
    };
    (@ command $name:ident $what:literal) => {
        fn $name(
            _: &$crate::context::Ctx, _: &$crate::auth::Auth, _: &$crate::util::Object, _: &$crate::http_boundary::TaskRequest,
        ) -> $crate::util::Res<serde_json::Value> {
            $crate::util::not_ported($what)
        }
    };
}

/// Functions that other parts call and nobody has ported yet: each returns the not-ported error.
///
/// ```ignore
/// crate::signatures! {
///     /// What the caller must know.
///     pub fn settle_ledger(ctx: &Ctx, repo: &RepoContent, request_id: &str) -> i64 = "settleLedger";
/// }
/// ```
///
/// The real type is `Res<i64>`, and stays so when the function is ported: the callers already use `?`. To port one, delete
/// its lines here and write the function with the same signature in the same file. Port it whole: a caller can not tell a
/// half from the whole.
#[macro_export]
macro_rules! signatures {
    ($($(#[$m:meta])* pub fn $name:ident($($arg:ident: $t:ty),* $(,)?) -> $ok:ty = $what:literal;)*) => { $(
        $(#[$m])*
        pub fn $name($($arg: $t),*) -> $crate::util::Res<$ok> {
            let _ = ($(&$arg,)*);
            $crate::util::not_ported($what)
        }
    )* };
}
