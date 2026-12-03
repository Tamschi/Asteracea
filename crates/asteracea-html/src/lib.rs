use std::fmt::{self, Arguments, Write};

use asteracea::{
	SizeHint, components,
	substrate::{Accumulation, Context, Substrate, SubstrateOnRender},
};
use inherent_associated_types::associate;

pub enum Html {}

impl Substrate for Html {
	type InitContext<'i> = ();
	type InitErrorDefault<'i> = !;
	type RenderContext<'r> = &'r mut dyn Write;
	type RenderTDefault<'r> = ();
	type RenderErrorDefault<'r> = fmt::Error;
}

impl<'r> Accumulation<'r> for Html {
	type RenderAccumulatorDefault = ();

	fn default_start_accumulation(
		_size_hint: SizeHint,
		_ctx: <Self::RenderContext<'r> as Context>::Reborrowed<'_>,
	) -> Self::RenderAccumulatorDefault {
	}

	fn default_finalize_accumulation(
		acc: Self::RenderAccumulatorDefault,
		_ctx: <Self::RenderContext<'r> as Context>::Reborrowed<'_>,
	) -> Result<Self::RenderTDefault<'r>, Self::RenderErrorDefault<'r>> {
		Ok(acc)
	}
}

impl<'r> SubstrateOnRender<'r, <Self as Accumulation<'r>>::RenderAccumulatorDefault, !> for Html {
	#[inline(always)]
	fn on_rendered(
		_acc: &mut <Self as Accumulation<'r>>::RenderAccumulatorDefault,
		_rendered: !,
		_ctx: <Self::RenderContext<'_> as Context>::Reborrowed<'_>,
	) -> Result<(), std::fmt::Error> {
		Ok(())
	}
}

impl<'r> SubstrateOnRender<'r, <Self as Accumulation<'r>>::RenderAccumulatorDefault, ()> for Html {
	#[inline(always)]
	fn on_rendered(
		_acc: &mut <Self as Accumulation<'r>>::RenderAccumulatorDefault,
		_rendered: <Self as Substrate>::RenderTDefault<'r>,
		_ctx: <Self::RenderContext<'_> as Context>::Reborrowed<'_>,
	) -> Result<(), std::fmt::Error> {
		Ok(())
	}
}

impl<'r> SubstrateOnRender<'r, <Self as Accumulation<'r>>::RenderAccumulatorDefault, Arguments<'_>>
	for Html
{
	#[inline(always)]
	fn on_rendered(
		_acc: &mut <Self as Accumulation<'r>>::RenderAccumulatorDefault,
		rendered: Arguments<'_>,
		ctx: <Self::RenderContext<'_> as Context>::Reborrowed<'_>,
	) -> Result<(), fmt::Error> {
		write!(ctx, "{}", rendered)
	}
}

impl<'r> SubstrateOnRender<'r, <Self as Accumulation<'r>>::RenderAccumulatorDefault, &'_ str>
	for Html
{
	#[inline(always)]
	fn on_rendered(
		_acc: &mut <Self as Accumulation<'r>>::RenderAccumulatorDefault,
		rendered: &'_ str,
		ctx: <Self::RenderContext<'_> as Context>::Reborrowed<'_>,
	) -> Result<(), fmt::Error> {
		write!(ctx, "{}", rendered)
	}
}

/// Built-in components:
#[associate]
impl Html {
	pub type a = A;
	pub type div = Div;
}

components! {
	#![substrate = Html]

	pub A => ;

	pub Div => ;
}
