use asteracea::{components, substrate::bounds::Projects};

components! {
	#![substrate = S
		//TODO: Should this require `IsSubstrate`?
		where S: 'static
			+ Projects<&'static str>
			//TODO: Fixme (without 'r): + Projects<std::fmt::Arguments<'r>>
	]

	pub Hello => "Hello, world!";
}
