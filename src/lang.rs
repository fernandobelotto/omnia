// The language of the app: English, or Portuguese when chosen in Settings.
use std::sync::atomic::{AtomicBool, Ordering};

static PT: AtomicBool = AtomicBool::new(false);

pub fn set(pt: bool) {
    PT.store(pt, Ordering::Relaxed);
}
pub fn pt() -> bool {
    PT.load(Ordering::Relaxed)
}
/// The text in the current language: `tr!("Hello, {name}", "Olá, {name}")`.
macro_rules! tr {
    ($en:literal, $pt:literal $(, $($a:tt)*)?) => {
        if $crate::lang::pt() { format!($pt $(, $($a)*)?) } else { format!($en $(, $($a)*)?) }
    };
}
