//! Substrate traits.\
//! These provide capabilities to [`components!`](`crate::components!`).

use crate::SizeHint;

pub mod bounds;

/// Required for all substrates. Informs signatures.
pub trait Substrate {
	type InitContext<'i>: Context;
	type InitErrorDefault<'i>;

	type RenderContext<'r>: Context;
	type RenderTDefault<'r>;
	type RenderErrorDefault<'r>;
}

pub trait DefaultStyles: Substrate {
	type DefaultStyles;
}

pub mod let_statements;

pub trait Accumulation<'r>: Substrate {
	type RenderAccumulatorDefault;
	fn default_start_accumulation(
		size_hint: SizeHint,
		ctx: <Self::RenderContext<'r> as Context>::Reborrowed<'_>,
	) -> Self::RenderAccumulatorDefault;
	fn default_finalize_accumulation(
		acc: Self::RenderAccumulatorDefault,
		ctx: <Self::RenderContext<'r> as Context>::Reborrowed<'_>,
	) -> Result<Self::RenderTDefault<'r>, Self::RenderErrorDefault<'r>>;
}

pub trait SubstrateOnRender<'r, RenderAccumulator, T>: Substrate {
	fn on_rendered(
		acc: &'_ mut RenderAccumulator,
		rendered: T,
		ctx: <Self::RenderContext<'r> as Context>::Reborrowed<'_>,
	) -> Result<(), Self::RenderErrorDefault<'r>>;
}

pub trait Context {
	type Reborrowed<'a>
	where
		Self: 'a;
	fn reborrow(&mut self) -> Self::Reborrowed<'_>;
}

impl<T: ?Sized> Context for &mut T {
	type Reborrowed<'a>
		= &'a mut T
	where
		Self: 'a;

	#[inline(always)]
	fn reborrow(&mut self) -> Self::Reborrowed<'_> {
		self
	}
}

impl<T: ?Sized> Context for &T {
	type Reborrowed<'a>
		= &'a T
	where
		Self: 'a;

	#[inline(always)]
	fn reborrow(&mut self) -> Self::Reborrowed<'_> {
		self
	}
}

impl Context for () {
	type Reborrowed<'a>
		= ()
	where
		Self: 'a;

	#[inline(always)]
	fn reborrow(&mut self) -> Self::Reborrowed<'_> {
		*self
	}
}

// /// Units are always supported, strictly via no-op accumulation.
// impl<'r, P: Render<'r, S>, S: Substrate> ContentParentOf<'r, S, ()> for P
// where
// 	P: ContentParent<'r, S>,
// {
// 	#[inline(always)]
// 	fn on_rendered(
// 		_acc: &'_ mut Self::RenderAccumulator,
// 		_ctx: <S as Substrate>::RenderContext<'r>,
// 		_rendered: (),
// 	) {
// 		// Do nothing.
// 	}
// }
