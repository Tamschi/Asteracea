use pinned_init::{pin_init_from_closure, PinInit};
use rhizome::{Repository, Waypoint};

use crate::{
	component::{Init, Render},
	substrate::Substrate,
};

//TODO: Use this?
/// Declares that a type is a style usable with [`Substrate`] `S`.
pub trait Styles<S: Substrate> {}

//TODO: Constrain the proxy implementation to have the same argument types!
pub trait Style<S: Substrate, C> {
	type Styled: Styled<Substrate = S, Wrapped = C>;
}

pub trait Styled {
	type Substrate: Substrate;
	type Wrapped;

	fn init<'i>(
		deps: &'i mut Waypoint<'i, dyn Repository>,
		args: <Self::Wrapped as Init<'i, Self::Substrate>>::InitArgs,
		ctx: <Self::Substrate as Substrate>::InitContext<'i>,
	) -> impl 'i + PinInit<Self, <Self::Wrapped as Init<'i, Self::Substrate>>::Error>
	where
		Self: 'i,
		Self::Wrapped: 'i + Init<'i, Self::Substrate>,
	{
		unsafe { pin_init_from_closure(|_this| unimplemented!()) }
	}

	// async fn init_async<'i, S: Substrate>(
	// 	deps: &'i mut Waypoint<'i, dyn Repository>,
	// 	args: <Self::Wrapped as InitAsync<'i, S>>::InitArgs,
	// 	ctx: <S as Substrate>::InitContext<'i>,
	// ) -> impl 'i + PinInit<Self, <Self::Wrapped as InitAsync<'i, S>>::Error>
	// where
	// 	Self: 'i + Sized,
	// 	Self::Wrapped: 'i + InitAsync<'i, S>,
	// 	S: 'i,
	// {
	// 	unsafe { pin_init_from_closure(|_this| unimplemented!()) }
	// }

	fn render<'r>(
		self: std::pin::Pin<&'r mut Self>,
		args: <Self::Wrapped as Render<'r, Self::Substrate>>::RenderArgs,
		content: <Self::Wrapped as Render<'r, Self::Substrate>>::RenderContent,
		ctx: <Self::Substrate as Substrate>::RenderContext<'r>,
	) -> Result<
		<Self::Wrapped as Render<'r, Self::Substrate>>::RenderT,
		<Self::Wrapped as Render<'r, Self::Substrate>>::Error,
	>
	where
		Self: 'r,
		Self::Wrapped: 'r + Render<'r, Self::Substrate>,
	{
		unimplemented!()
	}
}

impl<'i, T: 'i> Init<'i, T::Substrate> for T
where
	T: Styled<Wrapped: 'i + Init<'i, T::Substrate>>,
{
	type InitArgsBuilder = <T::Wrapped as Init<'i, T::Substrate>>::InitArgsBuilder;
	type InitArgs = <T::Wrapped as Init<'i, T::Substrate>>::InitArgs;
	type Error = <T::Wrapped as Init<'i, T::Substrate>>::Error;

	fn init(
		deps: &'i mut Waypoint<'i, dyn Repository>,
		args: Self::InitArgs,
		ctx: <T::Substrate as Substrate>::InitContext<'i>,
	) -> impl 'i + PinInit<Self, <Self as Init<'i, T::Substrate>>::Error> {
		T::init(deps, args, ctx)
	}
}

// impl<'i, T: 'i, S: 'i + Substrate> InitAsync<'i, S> for T
// where
// 	T: Styled<S, Wrapped: 'i + InitAsync<'i, S>>,
// {
// 	type InitArgsBuilder = <T::Wrapped as InitAsync<'i, S>>::InitArgsBuilder;
// 	type InitArgs = <T::Wrapped as InitAsync<'i, S>>::InitArgs;
// 	type Error = <T::Wrapped as InitAsync<'i, S>>::Error;

// 	async fn init_async(
// 		deps: &'i mut Waypoint<'i, dyn Repository>,
// 		args: Self::InitArgs,
// 		ctx: <S as Substrate>::InitContext<'i>,
// 	) -> impl 'i + PinInit<Self, <Self as InitAsync<'i, S>>::Error> {
// 		<T as Styled<S>>::init_async(deps, args, ctx)
// 	}
// }

impl<'r, T: 'r> Render<'r, T::Substrate> for T
where
	T: Styled<Wrapped: 'r + Render<'r, T::Substrate>>,
{
	type RenderArgsBuilder = <T::Wrapped as Render<'r, T::Substrate>>::RenderArgsBuilder;
	type RenderArgs = <T::Wrapped as Render<'r, T::Substrate>>::RenderArgs;
	type RenderContentBuilder = <T::Wrapped as Render<'r, T::Substrate>>::RenderContentBuilder;
	type RenderContent = <T::Wrapped as Render<'r, T::Substrate>>::RenderContent;
	type RenderT = <T::Wrapped as Render<'r, T::Substrate>>::RenderT;
	type Error = <T::Wrapped as Render<'r, T::Substrate>>::Error;

	fn render(
		self: std::pin::Pin<&'r mut Self>,
		args: Self::RenderArgs,
		content: Self::RenderContent,
		ctx: <T::Substrate as Substrate>::RenderContext<'r>,
	) -> Result<Self::RenderT, Self::Error> {
		<T as Styled>::render(self, args, content, ctx)
	}
}
