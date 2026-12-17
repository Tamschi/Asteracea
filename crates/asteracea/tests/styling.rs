use std::{marker::PhantomData, pin::Pin};

use asteracea::{
	component::{Init, Render},
	components,
	styles::{Style, Styled},
	substrate::Substrate,
};
use inherent_associated_types::associate;
use pinned_init::{pin_init_from_closure, PinInit};

mod _sub;

components! {
	#![substrate = _sub::Sub]

	pub Test => button.primary;
	pub Test2 => button.Big<!, !>;
	pub Test3 => button.primary.Big<!, !>;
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
	pub type big = Big<!, !>;
}

impl<'i, S: 'i + Substrate, C> Style<S, C> for Big<!, !>
where
	C: Init<'i, S>,
{
	type Styled = Big<C, S>;
}

pub struct Big<C, S>(C, PhantomData<S>);

impl<C, S: Substrate> Styled for Big<C, S> {
	type Substrate = S;
	type Wrapped = C;

	fn init<'i>(
		deps: &'i mut rhizome::Waypoint<'i, dyn rhizome::Repository>,
		args: <Self::Wrapped as Init<'i, S>>::InitArgs,
		ctx: <S as Substrate>::InitContext<'i>,
	) -> impl 'i + PinInit<Self, <Self::Wrapped as Init<'i, S>>::Error>
	where
		Self: 'i,
		Self::Wrapped: 'i + Init<'i, S>,
		S: 'i,
	{
		unsafe {
			pin_init_from_closure(|this: *mut Self| {
				C::init(deps, args, ctx).__pinned_init(&raw mut (*this).0)
			})
		}
	}

	fn render<'r>(
		self: Pin<&'r mut Self>,
		args: <Self::Wrapped as Render<'r, S>>::RenderArgs,
		content: <Self::Wrapped as Render<'r, S>>::RenderContent,
		ctx: <S as Substrate>::RenderContext<'r>,
	) -> Result<<Self::Wrapped as Render<'r, S>>::RenderT, <Self::Wrapped as Render<'r, S>>::Error>
	where
		Self: 'r,
		Self::Wrapped: 'r + Render<'r, S>,
		S: 'r,
	{
		unsafe { Pin::new_unchecked(&mut Pin::into_inner_unchecked(self).0) }
			.render(args, content, ctx)
	}
}
