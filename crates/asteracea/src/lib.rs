//! A lightweight but flexible web frontend framework in Rust.
//!
//! [![Zulip Chat](https://img.shields.io/endpoint?label=chat&url=https%3A%2F%2Fiteration-square-automation.schichler.dev%2F.netlify%2Ffunctions%2Fstream_subscribers_shield%3Fstream%3Dproject%252FAsteracea)](https://iteration-square.schichler.dev/#narrow/stream/project.2FAsteracea)
//!
//! # Features
//!
//! ## `"error-abort"`
//!
//! Reserved. Will be used to abort-the process on GUI error escalation.
//!
//! ## `"force-unwind"`
//!
//! Force the use of panics for `Escalation` propagation. This may improve code size and app performance.
//!
//! ## `"services"`
//!
//! TODO
//!
//! ## `"tracing"`
//!
//! Enables [`tracing`](https://docs.rs/tracing/0.1/tracing/) instrumentation of `::new` and `.render` functions
//! (on components generated using [`component`]).
//!
//! **Note:** This currently requires `tracing = { version = "0.1", default-features = false }` in your dependencies to resolve this crate.

#![doc(html_root_url = "https://docs.rs/asteracea/0.0.2")]
#![warn(clippy::pedantic, missing_docs)]
#![allow(clippy::match_bool)]
#![allow(clippy::redundant_closure_for_method_calls)]
#![allow(clippy::redundant_else)]
#![allow(clippy::semicolon_if_nothing_returned)]

//FIXME: This won't be necessary anymore once `$crate` is in use everywhere.
extern crate self as asteracea;

#[macro_export]
macro_rules! components {
	// Pass `$crate` to the procedural macro in a way that doesn't require parsing it.
	($($tt:tt)*) => {
		$crate::__::components!([$crate::__] $($tt)*);
	};
}

use std::ops::{Add, BitOr};

pub use bumpalo;
pub use lignin;
pub use try_lazy_init;

pub mod component;
pub mod substrate;

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
mod readme {}

//pub mod components; //TODO
pub mod include;
// pub mod services; //TODO

/// Types implementing this trait can be accepted as value by conditional attributes.
///
/// It's recommended to only implement this trait if the conversion is very cheap.
pub trait ConditionalAttributeValue<'a> {
	/// Borrows the attribute value as representative [`Option<&str>`].
	fn into_str_option(self) -> Option<&'a str>;
}

impl ConditionalAttributeValue<'static> for bool {
	#[inline]
	fn into_str_option(self) -> Option<&'static str> {
		match self {
			false => None,
			true => Some(""),
		}
	}
}

impl<'a> ConditionalAttributeValue<'a> for Option<&'a str> {
	#[inline]
	fn into_str_option(self) -> Self {
		self
	}
}

#[allow(non_snake_case)]
#[doc(hidden)]
pub mod __;

/// Provided to [`ContentParent::start_accumulation`] (and [`Accumulation::default_start_accumulation`])
/// with the semantics of [`Iterator::size_hint`].
///
/// This struct implements operators to make macro code more manageable.
pub struct SizeHint(pub usize, pub Option<usize>);

impl SizeHint {
	/// Use this only when a more precise determination isn't feasible.
	pub const UNKNOWN: Self = Self(0, None);

	pub const ZERO: Self = Self(0, Some(0));
	pub const ONE: Self = Self(1, Some(1));
}

/// Bounds-wise [`usize::saturating_add`].
impl Add for SizeHint {
	type Output = Self;

	#[inline(always)] //FIXME: `const`
	fn add(self, rhs: Self) -> Self::Output {
		Self(
			self.0.saturating_add(rhs.0),
			self.1.zip(rhs.1).map(|(a, b)| a.saturating_add(b)),
		)
	}
}

/// Range union.
impl BitOr for SizeHint {
	type Output = Self;

	#[inline(always)] //FIXME: `const`
	fn bitor(self, rhs: Self) -> Self::Output {
		Self(self.0.min(rhs.0), self.1.zip(rhs.1).map(|(a, b)| a.max(b)))
	}
}

#[doc(hidden)]
#[macro_export]
macro_rules! __state_type {
	($type:ty, $substrate:ty,) => {
		$type
	};
}

#[doc(hidden)]
#[macro_export]
/// `mut`<sup>?</sup>,
/// `&T` or `&mut T`.
macro_rules! __state_value {
	(($($value:tt)*), $substrate:ty,) => {
		$($value)*
	};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __state_access {
	($ptr:expr, $substrate:ty, $guarding_borrow:expr,,) => {
		unsafe { $crate::__::co_borrow($guarding_borrow, $ptr) }
	};
	($ptr:expr, $substrate:ty, $guarding_borrow:expr, mut,) => {
		unsafe { $crate::__::co_borrow_mut($guarding_borrow, $ptr) }
	};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __pin_type {
	($type:ty, $substrate:ty,) => {
		$type
	};
}

#[doc(hidden)]
#[macro_export]
/// `mut`<sup>?</sup>,
/// <code>[Pin](`std::pin::Pin`)&lt;&T></code> or <code>[Pin](`std::pin::Pin`)&lt;&mut T></code>.
macro_rules! __pin_value {
	(($($value:tt)*), $substrate:ty,) => {
		$($value)*
	};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __pin_access {
	($ptr:expr, $substrate:ty, $guarding_borrow:expr,,) => {
		unsafe { $crate::__::Pin::new_unchecked($crate::__::co_borrow($guarding_borrow, $ptr)) }
	};
	($ptr:expr, $substrate:ty, $guarding_borrow:expr, mut,) => {
		unsafe { $crate::__::Pin::new_unchecked($crate::__::co_borrow_mut($guarding_borrow, $ptr)) }
	};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __cell_type {
	($type:ty, $substrate:ty,) => {
		<$substrate as $crate::__::SignalCellTypes<$type>>::SignalArcDynCell
	};
}

#[doc(hidden)]
#[macro_export]
/// <code>&[SignalCellTypes](`substrate::let_statements::SignalCellTypes`)&lt;T>::[SignalDynCell](`substrate::let_statements::SignalCellTypes::SignalDynCell`)</code>
/// via [`cell`](`crate::substrate::let_statements::Cell::cell`).
macro_rules! __cell_value {
	(($($value:tt)*), $substrate:ty,) => {
		<$substrate as $crate::__::Cell<_>>::cell($($value)*)
	};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __cell_access {
	($ptr:expr, $substrate:ty, $guarding_borrow:expr,,) => {
		unsafe {
			$crate::__::co_borrow::<<$substrate as $crate::__::SignalCellTypes<_>>::SignalDynCell, _>(
				$guarding_borrow,
				$ptr,
			)
		}
	};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __cell_cyclic_type {
	($type:ty, $substrate:ty,) => {
		<$substrate as $crate::__::SignalCellTypes<$type>>::SignalArcDynCell
	};
}

#[doc(hidden)]
#[macro_export]
/// <code>&[SignalCellTypes](`substrate::let_statements::SignalCellTypes`)&lt;T>::[SignalDynCell](`substrate::let_statements::SignalCellTypes::SignalDynCell`)</code>
/// via [`cell_cyclic`](`crate::substrate::let_statements::CellCyclic::cell_cyclic`).
macro_rules! __cell_cyclic_value {
	(($($value:tt)*), $substrate:ty,) => {
		<$substrate as $crate::__::CellCyclic<_, _>>::cell_cyclic($($value)*)
	};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __cell_cyclic_access {
	($ptr:expr, $substrate:ty, $guarding_borrow:expr,,) => {
		unsafe {
			$crate::__::co_borrow::<<$substrate as $crate::__::SignalCellTypes<_>>::SignalDynCell, _>(
				$guarding_borrow,
				$ptr,
			)
		}
	};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __computed_type {
	($type:ty, $substrate:ty,) => {
		<$substrate as $crate::__::SignalTypes<$type>>::SignalArcDyn
	};
}

#[doc(hidden)]
#[macro_export]
/// <code>&[SignalTypes](`substrate::let_statements::SignalTypes`)&lt;T>::[SignalDyn](`substrate::let_statements::SignalTypes::SignalDyn`)</code>
/// via [`computed`](`crate::substrate::let_statements::Computed::computed`).
macro_rules! __computed_value {
	(($($value:tt)*), $substrate:ty,) => {
		<$substrate as $crate::__::Computed<_, _>>::computed(
			$crate::__extract_dot_use!($($value)*)
		)
	};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __computed_access {
	($ptr:expr, $substrate:ty, $guarding_borrow:expr,,) => {
		unsafe {
			$crate::__::co_borrow::<<$substrate as $crate::__::SignalTypes<_>>::SignalDyn, _>(
				$guarding_borrow,
				$ptr,
			)
		}
	};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __computed_uncached_type {
	($type:ty, $substrate:ty,) => {
		<$substrate as $crate::__::SignalTypes<$type>>::SignalArcDyn
	};
}

#[doc(hidden)]
#[macro_export]
/// <code>&[SignalTypes](`substrate::let_statements::SignalTypes`)&lt;T>::[SignalDyn](`substrate::let_statements::SignalTypes::SignalDyn`)</code>
/// via [`computed_uncached`](`crate::substrate::let_statements::ComputedUncached::computed_uncached`).
macro_rules! __computed_uncached_value {
	(($($value:tt)*), $substrate:ty,) => {
		<$substrate as $crate::__::ComputedUncached<_, _>>::computed_uncached(
			$crate::__extract_dot_use!($($value)*)
		)
	};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __computed_uncached_access {
	($ptr:expr, $substrate:ty, $guarding_borrow:expr,,) => {
		unsafe {
			$crate::__::co_borrow::<<$substrate as $crate::__::SignalTypes<_>>::SignalDyn, _>(
				$guarding_borrow,
				$ptr,
			)
		}
	};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __computed_uncached_mut_type {
	($type:ty, $substrate:ty,) => {
		<$substrate as $crate::__::SignalTypes<$type>>::SignalArcDyn
	};
}

#[doc(hidden)]
#[macro_export]
/// <code>&[SignalTypes](`substrate::let_statements::SignalTypes`)&lt;T>::[SignalDyn](`substrate::let_statements::SignalTypes::SignalDyn`)</code>
/// via [`computed_uncached_mut`](`crate::substrate::let_statements::ComputedUncachedMut::computed_uncached_mut`).
macro_rules! __computed_uncached_mut_value {
	(($($value:tt)*), $substrate:ty,) => {
		<$substrate as $crate::__::ComputedUncachedMut<_, _>>::computed_uncached_mut(
			$crate::__extract_dot_use!($($value)*)
		)
	};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __computed_uncached_mut_access {
	($ptr:expr, $substrate:ty, $guarding_borrow:expr,,) => {
		unsafe {
			$crate::__::co_borrow::<<$substrate as $crate::__::SignalTypes<_>>::SignalDyn, _>(
				$guarding_borrow,
				$ptr,
			)
		}
	};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __distinct_type {
	($type:ty, $substrate:ty,) => {
		<$substrate as $crate::__::SignalTypes<$type>>::SignalArcDyn
	};
}

#[doc(hidden)]
#[macro_export]
/// <code>&[SignalTypes](`substrate::let_statements::SignalTypes`)&lt;T>::[SignalDyn](`substrate::let_statements::SignalTypes::SignalDyn`)</code>
/// via [`distinct`](`crate::substrate::let_statements::Distinct::distinct`).
macro_rules! __distinct_value {
	(($($value:tt)*), $substrate:ty,) => {
		<$substrate as $crate::__::Distinct<_, _>>::distinct(
			$crate::__extract_dot_use!($($value)*)
		)
	};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __distinct_access {
	($ptr:expr, $substrate:ty, $guarding_borrow:expr,,) => {
		unsafe {
			$crate::__::co_borrow::<<$substrate as $crate::__::SignalTypes<_>>::SignalDyn, _>(
				$guarding_borrow,
				$ptr,
			)
		}
	};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __extract_dot_use {
	// Pass `$crate` to the procedural macro in a way that doesn't require parsing it.
	($($tt:tt)*) => {
		$crate::__::extract_dot_use!([$crate::__] $($tt)*)
	};
}
