use std::pin::Pin;

use asteracea::{
	component::{Init, Render},
	components,
	styles::Style,
	substrate::Substrate,
};
use inherent_associated_types::associate;
use pinned_init::{pin_init_from_closure, PinInit};

mod _sub;

components! {
	#![substrate = _sub::Sub]

	pub Test => button.primary;
	pub Test2 => button.Big<!>;
	pub Test3 => button.primary.Big<!>;
}

components! {
	#![substrate = _sub::Sub]
	#![styles = Styles]

	pub Test4 => button.big;
}

pub mod _5 {
	use asteracea::components;
	use inherent_associated_types::Associated;

	use super::_sub;

	components! {
		#![substrate = _sub::Sub]
		#![styles = Styles]

		pub Test5 => button.Associated!(_sub::SomeStyles[primary]);
	}
}

struct Styles(!);

#[associate]
impl Styles {
	pub type big = Big<!>;
}

pub struct Big<C>(C);

impl<'r, S: Substrate, C> Render<'r, S> for Big<C>
where
	C: Render<'r, S>,
{
	type RenderArgsBuilder = C::RenderArgsBuilder;
	type RenderArgs = C::RenderArgs;
	type RenderContentBuilder = C::RenderContentBuilder;
	type RenderContent = C::RenderContent;
	type RenderT = C::RenderT;
	type Error = C::Error;

	fn render(
		self: Pin<&'r mut Self>,
		args: Self::RenderArgs,
		content: Self::RenderContent,
		ctx: <S as Substrate>::RenderContext<'r>,
	) -> Result<Self::RenderT, Self::Error> {
		C::render(
			unsafe { Pin::new_unchecked(&mut Pin::into_inner_unchecked(self).0) },
			args,
			content,
			ctx,
		)
	}
}

impl<'i: 'i, S: 'i + Substrate, C> Init<'i, S> for Big<C>
where
	C: 'i + for<'i__> Init<'i__, S>,
{
	type InitArgsBuilder = <C as Init<'i, S>>::InitArgsBuilder;
	type InitArgs = <C as Init<'i, S>>::InitArgs;
	type Error = <C as Init<'i, S>>::Error;

	fn init(
		deps: &'i mut rhizome::Waypoint<'i, dyn rhizome::Repository>,
		args: Self::InitArgs,
		ctx: <S as Substrate>::InitContext<'i>,
	) -> impl 'i + pinned_init::PinInit<Self, <Self as Init<'i, S>>::Error> {
		unsafe {
			pin_init_from_closure(|this: *mut Self| {
				C::init(deps, args, ctx).__pinned_init(&raw mut (*this).0)
			})
		}
	}
}

impl<'i, S: 'i + Substrate, C> Style<S, C> for Big<!>
where
	C: Init<'i, S>,
{
	type Styled = Big<C>;
}
