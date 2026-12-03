#![cfg(false)]
use std::ops::Sub;

asteracea::components! {
	#![substrate = Sub]

	pub Greeting[
		user: &str = "and welcome to web gardening"
	] => "Hello, {}!"[user];
}
