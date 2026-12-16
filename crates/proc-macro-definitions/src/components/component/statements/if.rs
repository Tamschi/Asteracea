use loess::{
	grammar, quote_into_mixed_site,
	scaffold::{Parentheses, SquareBrackets},
};
use loess_rust::{
	attributes::OuterAttribute,
	ident::Identifier,
	lex::{
		keywords::{self, Else},
		token::punct::Colon,
	},
};
use loess_rust_opaque::ExpressionExceptStructExpression;
use proc_macro2::TokenStream;

use crate::components::{
	Context,
	component::statements::{StatementImpl, block::Block},
};

grammar! {
	pub enum If: PeekFrom, PopFrom {
		BracketIf(BracketIf),
		ParenIf(ParenIf),
	} else unreachable!() as &str;

	struct BracketIf: PeekFrom, PopFrom {
		bracket_if: SquareBrackets<keywords::If>,
		conditions: ExpressionExceptStructExpression, //TODO: Use proper `Conditions`.
		then: Block,
		r#else: Option<(Else, Block)>,
	}

	struct ParenIf: PeekFrom, PopFrom {
		bracket_if: Parentheses<keywords::If>,
		conditions: ExpressionExceptStructExpression, //TODO: Use proper `Conditions`.
		then: Block,
		r#else: Option<(Else, Block)>,
	}
}

impl StatementImpl for If {
	fn hint_size(
		&self,
		root: &TokenStream,
		context: &Context,
		content_parent: &TokenStream,
		attrs: &[OuterAttribute],
		tokens: &mut TokenStream,
	) {
		match self {
			If::BracketIf(b) => b.hint_size(root, context, content_parent, attrs, tokens),
			If::ParenIf(p) => p.hint_size(root, context, content_parent, attrs, tokens),
		};
	}

	fn boxed_emit(
		self: Box<Self>,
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
		match self {
			If::BracketIf(b) => b.emit(
				root,
				context,
				content_parent,
				additional_field_attrs,
				fields,
				attrs,
				init_proc,
				init_guards,
				render_proc,
			),
			If::ParenIf(p) => p.emit(
				root,
				context,
				content_parent,
				additional_field_attrs,
				fields,
				attrs,
				init_proc,
				init_guards,
				render_proc,
			),
		}
	}
}

impl StatementImpl for BracketIf {
	fn hint_size(
		&self,
		root: &TokenStream,
		_context: &Context,
		_content_parent: &TokenStream,
		_attrs: &[OuterAttribute],
		tokens: &mut TokenStream,
	) {
		// Always emits an accumulation.
		<dyn StatementImpl>::hint_size_one(self.bracket_if.span.join(), root, tokens);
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
		context @ Context { substrate, .. }: &Context,
		content_parent: &TokenStream,
		additional_field_attrs: &[&OuterAttribute],
		fields: &mut Vec<(Vec<OuterAttribute>, Identifier, Colon, TokenStream)>,
		attrs: &[OuterAttribute],
		init_proc: &mut TokenStream,
		init_guards: &mut Vec<Identifier>,
		render_proc: &mut TokenStream,
	) {
		#![expect(unused_parens)] //FIXME?: `loess`'s quote grammar currently trips ofter `r#else` in some places.

		let BracketIf {
			bracket_if: SquareBrackets {
				span,
				contents: r#if,
			},
			conditions,
			then,
			r#else,
		} = self;

		let additional_field_attrs = additional_field_attrs
			.iter()
			.copied()
			.chain(attrs.iter())
			.collect::<Vec<_>>();

		quote_into_mixed_site!(span.join(), root, render_proc, {
			{#for attr in attrs { {#(attr)} }}
			<{#(content_parent)} as {#root}::ContentParentOf<'_, {#(substrate)}, _>>::on_rendered(
				&mut acc,
				{
					//TODO?: Move the start of the accumulation into the branches to provide better size hints?
					let mut acc;
					{#(r#if, conditions)} {
						acc = <Self as {#root}::ContentParent<'r, {#(substrate)}>>::start_accumulation(
							{#({
								let mut tokens = TokenStream::new();
								then.hint_size(root, context, content_parent, attrs, &mut tokens);
								tokens
							})},
							{#root}::reborrow(&mut ctx),
						);
						{#({
							let mut render_proc = TokenStream::new();
							then.emit(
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
					} {#if let Some((r#else, else_block)) = (r#else) {
						{#(r#else)} {
							acc = <Self as {#root}::ContentParent<'r, {#(substrate)}>>::start_accumulation(
								{#({
									let mut tokens = TokenStream::new();
									else_block.hint_size(root, context, content_parent, attrs, &mut tokens);
									tokens
								})},
								{#root}::reborrow(&mut ctx),
							);
							{#({
								let mut render_proc = TokenStream::new();
								else_block.emit(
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
						}
					} else {
						else {
							acc = <Self as {#root}::ContentParent<'r, {#(substrate)}>>::start_accumulation(
								{#root}::SizeHint::ZERO,
								{#root}::reborrow(&mut ctx),
							);
						}
					}}
					<Self as {#root}::ContentParent<'r, {#(substrate)}>>::finalize_accumulation(acc, {#root}::reborrow(&mut ctx))?
				},
				{#root}::reborrow(&mut ctx),
			)?;
		});
	}
}

impl StatementImpl for ParenIf {
	fn hint_size(
		&self,
		root: &TokenStream,
		context: &Context,
		content_parent: &TokenStream,
		attrs: &[OuterAttribute],
		tokens: &mut TokenStream,
	) {
		todo!("According to branch.")
	}

	fn boxed_emit(
		self: Box<Self>,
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
		todo!("`(if)` state managements")
	}
}
