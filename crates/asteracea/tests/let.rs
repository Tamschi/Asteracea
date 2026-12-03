mod _sub;

use std::{marker::PhantomPinned, pin::Pin};

struct Pinned {
	_phantom: PhantomPinned,
}

impl Pinned {
	fn new() -> Self {
		Self {
			_phantom: PhantomPinned,
		}
	}

	fn when_pinned(self: Pin<&Self>) {
		let _ = self;
	}

	fn when_pinned_mut(self: Pin<&mut Self>) {}
}

asteracea::components! {
	#![substrate = _sub::Sub]

	pub Test => {
		//TODO: Colour `use` as keyword.
		let a: Pinned = use pin!(Pinned::new());
		let mut b: Pinned = use pin!(Pinned::new());

		(let) cell: i32 = use cell!(0);
		[let] cyclic: i32 = use cell_cyclic!(move |_weak| cell.get());
		let computed: i32 = use computed!(|| cell.use.get());
		[let] distinct: i32 = use distinct!(|| cell.use.get());
		[let] uncached: i32 = use computed_uncached!(|| computed.use.get());
		(let) uncached_mut: i32 = use computed_uncached_mut!(|| cell.use.get());

		({
			// In `init`.
			a.when_pinned();
			b.as_ref().when_pinned();
			b.as_mut().when_pinned_mut();

			cell.set_if_distinct(1);
			let _ = uncached_mut;
		})
		[{
			// In `render`.
			a.when_pinned();
			b.as_ref().when_pinned();
			b.as_mut().when_pinned_mut();
		}]
		"{}, {}, {}, {}"[computed.get(), distinct.get(), cyclic.get(), uncached.get()];
	}

	pub Test2(maybe: bool)[maybe: bool] => {
		// (if) maybe {
		// 	let _a: char = use state!('a');
		// } else {
		// 	let mut _b: char = use state!('b');
		// }

		[if] maybe {
			let _a: char = use state!('a');
		} else {
			let mut _b: char = use state!('b');
		}
	}
}
