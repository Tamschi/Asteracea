use std::ops::ControlFlow::Continue;

use loess::{
	Errors, Input, IntoTokens, PeekFrom, PopFrom, SimpleSpanned, grammar, quote_into_mixed_site,
	scaffold::{CurlyBraces, Greedy, Optimistic, Parentheses, SquareBrackets},
};
use loess_rust::{
	attributes::OuterAttribute,
	ident::Identifier,
	lex::{
		keywords::Await,
		token::punct::{Colon, Dot, Semi},
	},
};
use loess_rust_opaque::Type;
use proc_macro2::{Ident, Span, TokenStream, TokenTree};

use crate::components::{Context, component::statements::StatementImpl};

use super::{Statement, Storage};

grammar! {
	pub struct Child: PopFrom {
		pub r#type: Type,
		pub styles: Greedy<Vec<Style>>,
		pub new_args: Option<Parentheses>,
		pub dot_await: Option<(Dot, Await)>,
		pub render_args: Option<SquareBrackets>,
		pub storage: Option<Storage>,
		pub children: ChildChildren,
	}

	pub struct Style: PopFrom {
		pub dot: Dot,
		pub r#type: Type,
	}

	pub enum ChildChildren: PopFrom {
		Void(Semi),
		Braces(CurlyBraces<Optimistic<Vec<Statement>>>), //TODO: Named slots.
	} else "Expected `;` or `{`.";
}

impl PeekFrom for Style {
	fn peek_from(input: &Input) -> bool {
		input.peek(|[dot, ident], _| {
			matches!(dot, TokenTree::Punct(punct) if punct.as_char() == '.')
				&& matches!(ident, TokenTree::Ident(ident) if ident.to_string() != "await")
		})
	}
}

impl ChildChildren {
	fn span(&self) -> Span {
		match self {
			ChildChildren::Void(semi) => semi.semi.span(),
			ChildChildren::Braces(braces) => braces.span.join(),
		}
	}
}

impl StatementImpl for Child {
	fn hint_size(
		&self,
		root: &TokenStream,
		_context: &Context,
		_content_parent: &TokenStream,
		attrs: &[OuterAttribute],
		tokens: &mut TokenStream,
	) {
		<dyn StatementImpl>::hint_size_one(self.children.span(), root, tokens);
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
		Context {
			substrate,
			styles: style_system,
		}: &Context,
		content_parent: &TokenStream,
		additional_field_attrs: &[&OuterAttribute],
		fields: &mut Vec<(Vec<OuterAttribute>, Identifier, Colon, TokenStream)>,
		attrs: &[OuterAttribute],
		init_proc: &mut TokenStream,
		init_guards: &mut Vec<Identifier>,
		render_proc: &mut TokenStream,
	) {
		let Child {
			r#type,
			styles,
			new_args,
			dot_await,
			render_args,
			storage,
			children,
		} = self;

		let (mut r#type, span) = (|| {
			let mut tokens = TokenStream::new();
			r#type.into_tokens(root, &mut tokens);
			let mut input = Input {
				tokens: tokens.into_iter().collect(),
				end: Span::mixed_site(),
			};
			let span = input.front_span();
			(
				if input.len() == 1
					&& let Continue(Some(identifier)) =
						Identifier::peek_pop_from(&mut input, &mut Errors::new())
				{
					let mut tokens = TokenStream::new();
					if let Some(first) = identifier.0.to_string().chars().next()
						&& first.is_lowercase()
					{
						quote_into_mixed_site!(identifier.span(), root, &mut tokens, {
							{#root}::Associated!({#(substrate)}[{#(identifier)}])
						});
					} else {
						identifier.into_tokens(root, &mut tokens);
					}
					tokens
				} else {
					input.tokens.into_iter().collect()
				},
				span,
			)
		})();

		for Style {
			dot,
			r#type: type_inner,
		} in styles
		{
			r#type = {
				//TODO
				let mut tokens = TokenStream::new();
				let mut input = {
					let mut tokens = TokenStream::new();
					type_inner.into_tokens(root, &mut tokens);
					Input {
						tokens: tokens.into_iter().collect(),
						end: Span::mixed_site(),
					}
				};
				if input.len() == 1
					&& let Continue(Some(identifier)) =
						Identifier::peek_pop_from(&mut input, &mut Errors::new())
				{
					if let Some(first) = identifier.0.to_string().chars().next()
						&& first.is_lowercase()
					{
						quote_into_mixed_site!(dot.dot.span(), root, &mut tokens, {
							<{#root}::Associated!({#(style_system)}[{#(identifier)}])
								as {#root}::Style<{#(substrate)}, {#(r#type)}>
							>::Styled
						});
					} else {
						quote_into_mixed_site!(dot.dot.span(), root, &mut tokens, {
							<{#(identifier)} as {#root}::Style<{#(substrate)}, {#(r#type)}>>::Styled
						})
					}
				} else {
					let type_inner = input.tokens.into_iter().collect::<TokenStream>();
					quote_into_mixed_site!(dot.dot.span(), root, &mut tokens, {
						<{#(type_inner)} as {#root}::Style<{#(substrate)}, {#(r#type)}>>::Styled
					})
				}
				tokens
			};
		}

		let field_name = Ident::new(
			&format!("__Asteracea__child_{}", fields.len()),
			span.resolved_at(Span::mixed_site()),
		);
		fields.push((
			attrs.to_owned(),
			Identifier(field_name.clone()),
			Colon::default(),
			r#type.clone(),
		));

		let mut content_guards: Vec<Identifier> = vec![];

		let mut as_init: TokenStream = TokenStream::new();
		quote_into_mixed_site!(span, root, &mut as_init, {
			<{#(&r#type)} as {#root}::{#if dot_await.is_some() {
				InitAsync
			} else {
				Init
			}}<'_, {#(substrate)}>>
		});
		let as_init = as_init;
		let mut as_render = TokenStream::new();
		quote_into_mixed_site!(span, root, &mut as_render, {
			<{#(r#type)} as {#root}::Render<'_, {#(substrate)}>>
		});
		let as_render = as_render;
		quote_into_mixed_site!(span, root, init_proc, {
			let {#({
				let guard = Identifier(Ident::new(&format!("init_guard_{}", init_guards.len()), span.resolved_at(Span::mixed_site())));
				init_guards.push(guard.clone());
				guard
			})} = {
				let child_init = {
					{#(&as_init)}::init(
						deps.as_dyn_mut(),
						<{#(as_init)}::InitArgsBuilder as {#root}::Default>::default()
							//TODO
							.build(), //TODO: Should the build call go through a trait, too?
						{#root}::reborrow(&mut ctx),
					)
				};
				let child_guard = unsafe {
					{#root}::pinned_init_and_guard(child_init, &raw mut (*this).{#(&field_name)})?
				};

				//TODO: Init content children.

				(
					{#for guard in content_guards.into_iter().rev() {
						{#(guard)},
					}}
					child_guard,
				)
			};
		});

		quote_into_mixed_site!(span, root, render_proc, {
			<{#(content_parent)} as {#root}::ContentParentOf<'_, {#(substrate)}, _>>::on_rendered(
				&mut acc,
				{#(&as_render)}::render(
					unsafe { {#root}::Pin::new_unchecked(&mut (*this).{#(field_name)}) },
					<{#(&as_render)}::RenderArgsBuilder as {#root}::Default>::default()
						//TODO
						.build(),
					<{#(as_render)}::RenderContentBuilder as {#root}::Default>::default()
						//TODO
						.build(),
					{#root}::reborrow(&mut ctx),
				)?,
				{#root}::reborrow(&mut ctx),
			)?;
			//TODO
		});
	}
}
