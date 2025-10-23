use ::gmod::{gmcl::override_stdout, gmod13_close, gmod13_open, lua::State};

mod constants;

#[gmod13_open]
fn gmod13_open(lua: State) -> i32 {
	// why is every function unsafe
	// oh.
	// wait.
	// State is a wrapper around a raw pointer public field...
	// ...
	// just make it private and State::new unsafe...?
	if !unsafe { lua.is_server() } {
		println!(
			"[gilrsmod] Augmented human C4-621—Raven. Is this correct? You...attempted to load gilrsmod outside the client? But how did you...? What were you thinking?! This is all very confusing... But thank you for participating."
		);

		return 0;
	}

	override_stdout();

	println!("[gilrsmod] wa!");

	0
}

#[gmod13_close]
fn gmod13_close(_: State) -> i32 {
	println!("[gilrsmod] wa...");

	0
}
