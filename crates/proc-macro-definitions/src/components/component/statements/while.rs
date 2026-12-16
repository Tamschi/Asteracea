use loess::{grammar, quote_into_mixed_site, scaffold::SquareBrackets};
use loess_rust::{
	attributes::OuterAttribute,
	ident::Identifier,
	lex::{keywords::While, token::punct::Colon},
};
use loess_rust_opaque::ExpressionExceptStructExpression;
use proc_macro2::TokenStream;

use crate::components::{
	Context,
	component::statements::{StatementImpl, block::Block},
};

grammar! {
	pub struct BracketWhile: PeekFrom, PopFrom {
		pub bracket_while: SquareBrackets<While>,
		pub expression: ExpressionExceptStructExpression,
		pub block: Block,
	}
}

impl StatementImpl for BracketWhile {
	fn hint_size(
		&self,
		root: &TokenStream,
		_context: &Context,
		_content_parent: &TokenStream,
		_attrs: &[OuterAttribute],
		tokens: &mut TokenStream,
	) {
		<dyn StatementImpl>::hint_size_unknown(self.bracket_while.span.join(), root, tokens);
	}

	fn boxed_emit(
		self: std::boxed::Box<Self>,
		root: &TokenStream,
		context: &Context,
		content_parent: &TokenStream,
		additional_field_attrs: &[&OuterAttribute],
		fields: &mut Vec<(Vec<OuterAttribute>, Identifier, Colon, TokenStream)>,
		attrs: &[OuterAttribute],
		init_proc: &mut TokenStream,
		init_guards: &mut Vec<Identifier>,
		render_proc: &mut TokenStream,
	) {
		self.emit(
			root,
			context,
			content_parent,
			additional_field_attrs,
			fields,
			attrs,
			init_proc,
			init_guards,
			render_proc,
		);
	}

	fn emit(
		self,
		root: &TokenStream,
		context: &Context,
		content_parent: &TokenStream,
		additional_field_attrs: &[&OuterAttribute],
		fields: &mut Vec<(Vec<OuterAttribute>, Identifier, Colon, TokenStream)>,
		attrs: &[OuterAttribute],
		init_proc: &mut TokenStream,
		init_guards: &mut Vec<Identifier>,
		render_proc: &mut TokenStream,
	) {
		let BracketWhile {
			bracket_while: SquareBrackets {
				span,
				contents: r#while,
			},
			expression,
			block,
		} = self;

		let additional_field_attrs = additional_field_attrs
			.iter()
			.copied()
			.chain(attrs.iter())
			.collect::<Vec<_>>();

		quote_into_mixed_site!(span.join(), root, render_proc, {
			{#for attr in attrs { {#(attr)} }}
			<{#(content_parent)} as {#root}::ContentParentOf<'_, {#(&context.substrate)}, _>>::on_rendered(
				&mut acc,
				{
					let mut acc = <Self as {#root}::ContentParent<'r, {#(&context.substrate)}>>::start_accumulation({#root}::SizeHint::UNKNOWN, {#root}::reborrow(&mut ctx));
					{#(r#while, expression, {
						let mut render_proc = TokenStream::new();
						block.emit(
							root,
							context,
							content_parent,
							&additional_field_attrs,
							fields,
							&[],
							init_proc,
							init_guards,
							&mut render_proc,
						);
						render_proc
					})}
					<Self as {#root}::ContentParent<'r, {#(&context.substrate)}>>::finalize_accumulation(acc, {#root}::reborrow(&mut ctx))?
				},
				{#root}::reborrow(&mut ctx),
			)?;
		});
	}
}
