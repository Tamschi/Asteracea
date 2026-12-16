use crate::__::Substrate;

//TODO: Use this?
/// Declares that a type is a style usable with [`Substrate`] `S`.
pub trait Styles<S: Substrate> {}

//TODO: Constrain the proxy implementation to have the same argument types!
pub trait Style<S: Substrate, C> {
	type Styled;
}
