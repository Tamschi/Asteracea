//! Component traits, plus modules that explain features.\
//! [`components!`](`crate::components!`) implements and uses these for you.

use std::{future::Future, pin::Pin};

use pinned_init::PinInit;
use rhizome::{Repository, Waypoint};

use crate::{
	substrate::{Context, Substrate},
	SizeHint,
};

#[doc(inline)]
/// `let pattern: Type = use mode!(…);` statements.
///
/// These statements persist resources in some shape or form
/// (depending on the chosen `mode` macro below) and bind it in
/// [`Init::init`]/[`InitAsync::init_async`] and/or [`Render::render`].
///
/// ```rust
/// # use std::marker::PhantomPinned;
/// #
/// # struct Pinned {
/// # 	_phantom: PhantomPinned
/// # }
/// #
/// # impl Pinned {
/// # 	fn new() -> Self {
/// # 		Self { _phantom: PhantomPinned }
/// # 	}
/// #
/// # 	fn when_pinned(self: Pin<&Self>) {
/// # 		let _ = self;
/// # 	}
/// #
/// # 	fn when_pinned_mut(self: Pin<&mut Self>) {
/// # 	}
/// # }
/// #
/// asteracea::components! {
/// 	#![substrate = Sub]
///
/// 	Test => {
/// 		let a: Pinned = use pin!(Pinned::new());
/// 		let mut b: Pinned = use pin!(Pinned::new());
///
/// 		({
/// 			// In `init`.
/// 			a.when_pinned();
/// 			b.when_pinned();
/// 			b.as_mut().when_pinned_mut();
/// 		})
/// 		[{
/// 			// In `render`.
/// 			a.when_pinned();
/// 			b.when_pinned();
/// 			b.as_mut().when_pinned_mut();
/// 		}]
/// 	}
/// }
/// ```
///
/// You can write `(let)` or `[let]` to bind the resource only in
/// `init` or `render`, respectively.
///
/// To create plain bindings and variables in `init` and/or `render`,
/// omit `use`. The type is optional, in that case. `let` without any
/// brackets will insert the statement verbatim in both functions.
pub use crate::__::let_macros::value as let_statements;

pub trait Init<'i, 'r, S: Substrate>: Render<'r, S> {
	type InitArgsBuilder: Default;
	type InitArgs;
	type Error;

	fn init(
		deps: &'i mut Waypoint<'i, dyn Repository>,
		args: Self::InitArgs,
		ctx: S::InitContext<'i>,
	) -> impl 'i + PinInit<Self, <Self as Init<'i, 'r, S>>::Error>;
}

pub trait InitAsync<'i, 'r, S: Substrate>: Render<'r, S> {
	type InitArgsBuilder: Default;
	type InitArgs;
	type Error;

	fn init_async(
		deps: &'i mut Waypoint<'i, dyn Repository>,
		args: Self::InitArgs,
		ctx: S::InitContext<'i>,
	) -> impl 'i + Future<Output = impl 'i + PinInit<Self, <Self as InitAsync<'i, 'r, S>>::Error>>;
}

pub trait Render<'r, S: Substrate> {
	type RenderArgsBuilder: Default;
	type RenderArgs;
	type RenderContentBuilder: Default;
	type RenderContent;
	type RenderT;
	type Error;

	fn render(
		self: Pin<&'r mut Self>,
		args: Self::RenderArgs,
		content: Self::RenderContent,
		ctx: S::RenderContext<'r>,
	) -> Result<Self::RenderT, Self::Error>;
}

//TODO: Hide this somewhere.
pub trait ContentParent<'r, S: Substrate>: Render<'r, S> {
	type RenderAccumulator;

	fn start_accumulation(
		size_hint: SizeHint,
		ctx: <S::RenderContext<'r> as Context>::Reborrowed<'_>,
	) -> Self::RenderAccumulator;
	fn finalize_accumulation(
		acc: Self::RenderAccumulator,
		ctx: <S::RenderContext<'r> as Context>::Reborrowed<'_>,
	) -> Result<Self::RenderT, Self::Error>;
}

pub trait ContentParentOf<'r, S: Substrate, T>: ContentParent<'r, S> {
	fn on_rendered(
		acc: &'_ mut Self::RenderAccumulator,
		rendered: T,
		ctx: <S::RenderContext<'r> as Context>::Reborrowed<'_>,
	) -> Result<(), Self::Error>;
}
