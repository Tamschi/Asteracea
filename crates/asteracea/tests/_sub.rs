use std::{fmt, future::Future, pin::Pin};

use asteracea::{
	component::{Init, InitAsync, Render},
	components,
	styles::Style,
	substrate::{
		let_statements::{
			Cell, CellCyclic, Computed, ComputedUncached, ComputedUncachedMut, Distinct,
			SignalCellTypes, SignalTypes,
		},
		Accumulation, Context, DefaultStyles, Substrate, SubstrateOnRender,
	},
	SizeHint,
};
use flourish::{
	GlobalSignalsRuntime, Signal, SignalArcDyn, SignalArcDynCell, SignalDyn, SignalDynCell,
	SignalWeakDynCell,
};
use inherent_associated_types::associate;
use pinned_init::{pin_data, pin_init_from_closure, try_pin_init, PinInit};

pub struct Sub(!);

pub struct ErrorDefault;

impl Substrate for Sub {
	type InitContext<'i> = ();
	type InitErrorDefault<'i> = ErrorDefault;
	type RenderContext<'r> = ();
	type RenderTDefault<'r> = ();
	type RenderErrorDefault<'r> = ErrorDefault;
}

impl From<()> for ErrorDefault {
	fn from((): ()) -> Self {
		ErrorDefault
	}
}

impl From<!> for ErrorDefault {
	fn from(value: !) -> Self {
		value
	}
}

impl<'r> Accumulation<'r> for Sub {
	type RenderAccumulatorDefault = ();

	fn default_start_accumulation(
		_size_hint: SizeHint,
		_ctx: <Self::RenderContext<'r> as Context>::Reborrowed<'_>,
	) -> Self::RenderAccumulatorDefault {
		// Do nothing.
	}

	fn default_finalize_accumulation(
		_acc: Self::RenderAccumulatorDefault,
		_ctx: <Self::RenderContext<'r> as Context>::Reborrowed<'_>,
	) -> Result<Self::RenderTDefault<'r>, Self::RenderErrorDefault<'r>> {
		// Do nothing.
		Ok(())
	}
}

impl<'r> SubstrateOnRender<'r, <Self as Accumulation<'r>>::RenderAccumulatorDefault, ()> for Sub {
	fn on_rendered(
		_acc: &'_ mut <Self as Accumulation<'r>>::RenderAccumulatorDefault,
		_rendered: (),
		_ctx: <Self::RenderContext<'r> as Context>::Reborrowed<'_>,
	) -> Result<(), ErrorDefault> {
		Ok(())
	}
}

impl<'r> SubstrateOnRender<'r, <Self as Accumulation<'r>>::RenderAccumulatorDefault, !> for Sub {
	fn on_rendered(
		_acc: &'_ mut <Self as Accumulation<'r>>::RenderAccumulatorDefault,
		_rendered: !,
		_ctx: <Self::RenderContext<'r> as Context>::Reborrowed<'_>,
	) -> Result<(), ErrorDefault> {
		Ok(())
	}
}

impl<'r> SubstrateOnRender<'r, <Self as Accumulation<'r>>::RenderAccumulatorDefault, &'static str>
	for Sub
{
	fn on_rendered(
		_acc: &'_ mut <Self as Accumulation<'r>>::RenderAccumulatorDefault,
		_rendered: &'static str,
		_ctx: <Self::RenderContext<'r> as Context>::Reborrowed<'_>,
	) -> Result<(), ErrorDefault> {
		Ok(())
	}
}

impl<'r>
	SubstrateOnRender<'r, <Self as Accumulation<'r>>::RenderAccumulatorDefault, fmt::Arguments<'r>>
	for Sub
{
	fn on_rendered(
		_acc: &'_ mut <Self as Accumulation<'r>>::RenderAccumulatorDefault,
		_rendered: fmt::Arguments<'r>,
		_ctx: <Self::RenderContext<'r> as Context>::Reborrowed<'_>,
	) -> Result<(), ErrorDefault> {
		Ok(())
	}
}

impl<T: 'static + Send> SignalTypes<T> for Sub {
	type SignalDyn = SignalDyn<'static, T, GlobalSignalsRuntime>;
	type SignalArcDyn = SignalArcDyn<'static, T, GlobalSignalsRuntime>;
}

impl<T: 'static + Send> SignalCellTypes<T> for Sub {
	type SignalDynCell = SignalDynCell<'static, T, GlobalSignalsRuntime>;
	type SignalArcDynCell = SignalArcDynCell<'static, T, GlobalSignalsRuntime>;
}

impl<T: 'static + Send> Cell<T> for Sub {
	fn cell(initial_value: T) -> Self::SignalArcDynCell {
		Signal::cell(initial_value).into_dyn_cell()
	}
}

impl<T: 'static + Send, F: FnOnce(&SignalWeakDynCell<T, GlobalSignalsRuntime>) -> T>
	CellCyclic<T, F> for Sub
{
	fn cell_cyclic(make_initial_value: F) -> Self::SignalArcDynCell {
		Signal::cell_cyclic(make_initial_value).into_dyn_cell()
	}
}

impl<T: 'static + Send, F: 'static + Send + FnMut() -> T> Computed<T, F> for Sub {
	fn computed(fn_pin: F) -> Self::SignalArcDyn {
		Signal::computed(fn_pin).into_dyn()
	}
}

impl<T: 'static + Send, F: 'static + Send + Sync + Fn() -> T> ComputedUncached<T, F> for Sub {
	fn computed_uncached(fn_pin: F) -> Self::SignalArcDyn {
		Signal::computed_uncached(fn_pin).into_dyn()
	}
}

impl<T: 'static + Send, F: 'static + Send + FnMut() -> T> ComputedUncachedMut<T, F> for Sub {
	fn computed_uncached_mut(fn_pin: F) -> Self::SignalArcDyn {
		Signal::computed_uncached_mut(fn_pin).into_dyn()
	}
}

impl<T: 'static + Send, F: 'static + Send + FnMut() -> T> Distinct<T, F> for Sub {
	fn distinct(fn_pin: F) -> Self::SignalArcDyn {
		Signal::computed(fn_pin).into_dyn()
	}
}

#[associate]
impl Sub {
	pub type div = Div;
	pub type span = Span;
	pub type button = Button;
}

components! {
	#![substrate = Sub]

	pub Div => ;
	pub Span => ;
	pub Button => ;
}

impl DefaultStyles for Sub {
	type DefaultStyles = SomeStyles;
}

pub struct SomeStyles(!);

#[associate]
impl SomeStyles {
	pub type primary = Primary<!>;
}

pub struct Primary<C>(C);

impl<'r, S: Substrate, C> Render<'r, S> for Primary<C>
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

impl<'i: 'i, S: 'i + Substrate, C> Init<'i, S> for Primary<C>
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

impl<'i, S: 'i + Substrate, C> Style<S, C> for Primary<!>
where
	C: Init<'i, S>,
{
	type Styled = Primary<C>;
}
