//! Pinions
//!

#![cfg_attr(feature = "no_std", no_std)]

#[cfg(all(feature = "std-core", feature = "no_std-core"))]
compile_error!(
    "Feature conflict: You cannot enable both 'std-core' and 'no_std-core' features at the same time. \
                Choose exactly one."
);

#[cfg(not(any(feature = "std-core", feature = "no_std-core")))]
compile_error!(
    "Feature missing: You must enable either 'std-core' or 'no_std-core' feature. \
                Leaving both disabled is not allowed."
);

#[cfg(all(feature = "alloc", feature = "no_alloc"))]
compile_error!(
    "Feature conflict: You cannot enable both 'alloc' and 'no_alloc' features at the same time. \
                Choose exactly one."
);

#[cfg(not(any(feature = "alloc", feature = "no_alloc")))]
compile_error!(
    "Feature missing: You must enable either 'alloc' or 'no_alloc' feature. \
                Leaving both disabled is not allowed."
);

pub mod prelude;

#[cfg(feature = "no_alloc")]
pub use heapless;

#[cfg(feature = "no_std-core")]
pub use embedded_time;

mod app_trait;
mod ctx;
mod shape;
mod windows;

#[cfg(feature = "std-core")]
mod std_run;

#[cfg(feature = "std-core")]
pub use std_run::*;

pub use app_trait::*;
pub use ctx::*;
pub use shape::*;
pub use windows::*;

#[cfg(feature = "std-core")]
pub use std::sync::Arc;

#[cfg(feature = "std-core")]
pub use std::time::Instant;

#[cfg(feature = "no_std-core")]
pub use embedded_time::Instant;

#[cfg(feature = "std")]
pub type Vect<T, const N: usize> = Vec<T>;

#[cfg(feature = "no_std")]
pub type Vect<T, const N: usize> = heapless::Vec<T, N>;

#[cfg(feature = "std")]
pub type Str<const N: usize> = String;

#[cfg(feature = "no_std")]
pub type Str<const N: usize> = heapless::String<N>;

pub trait ToPStr<const N: usize> {
    fn to_pstr(&self) -> Str<N>;
}

impl<const N: usize> ToPStr<N> for str {
    fn to_pstr(&self) -> Str<N> {
        let mut s = Str::<N>::new();
        s.push_str(self);
        s
    }
}

pub struct Color {
    r: u8,
    g: u8,
    b: u8,
    a: u8,
}

pub enum Flow {
    Wait,
    // TODO: Add a way to wait until a specific time
    //WaitUntil(Instant),
    Poll,
}

impl Default for Flow {
    fn default() -> Self {
        Self::new()
    }
}

impl Flow {
    pub fn new() -> Self {
        Self::Wait
    }
}
