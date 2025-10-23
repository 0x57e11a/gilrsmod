#![feature(internal_output_capture)]

use {
	crate::constants::Buttons,
	::arrayvec::ArrayVec,
	::bitflags::Flags,
	::core::str::FromStr,
	::gilrs::{GamepadId, Gilrs, GilrsBuilder, ff::Effect},
	::gmod::{lua::State, lua_string as lstr},
	::std::{
		collections::HashSet,
		fs::OpenOptions,
		sync::{LazyLock, Mutex},
	},
};

mod constants;
mod library;
mod log;

pub struct Data {
	gilrs: Gilrs,
	controllers: ArrayVec<ControllerState, { constants::XUSER_MAX_COUNT as usize }>,
}

type IdSet = HashSet<(usize, GamepadId)>;

impl Data {
	pub fn lookup(&mut self, gamepad: GamepadId) -> Option<(usize, &mut ControllerState)> {
		self.controllers
			.iter_mut()
			.enumerate()
			.find(|(_, cont)| cont.gamepad == gamepad)
	}

	pub fn update_controllers(&mut self) -> (IdSet, IdSet) {
		// constant max power signal, we use the gain method to adjust it for setRumble
		fn rumble_effect(gilrs: &mut Gilrs, strong: bool) -> Effect {
			use ::gilrs::ff::*;

			EffectBuilder::new()
				.add_effect(BaseEffect {
					kind: if strong {
						BaseEffectType::Strong {
							magnitude: u16::MAX,
						}
					} else {
						BaseEffectType::Weak {
							magnitude: u16::MAX,
						}
					},
					scheduling: Replay {
						after: Ticks::from_ms(0),
						play_for: Ticks::from_ms(10),
						with_delay: Ticks::from_ms(0),
					},
					envelope: Envelope {
						attack_length: Ticks::from_ms(0),
						attack_level: 1.0,
						fade_length: Ticks::from_ms(0),
						fade_level: 1.0,
					},
				})
				.repeat(Repeat::Infinitely)
				.finish(gilrs)
				.unwrap()
		}

		let mut old = HashSet::with_capacity(constants::XUSER_MAX_COUNT as usize);
		for (i, cont) in self.controllers.iter().enumerate() {
			old.insert((i, cont.gamepad));
		}

		println!("[gilrsmod]   controllers:");

		self.controllers.clear();

		let ids: ArrayVec<GamepadId, { constants::XUSER_MAX_COUNT as usize }> = self
			.gilrs
			.gamepads()
			.take(constants::XUSER_MAX_COUNT as usize)
			.map(|(id, _)| id)
			.collect();

		for (i, id) in ids.into_iter().enumerate() {
			let soft = rumble_effect(&mut self.gilrs, false);
			let hard = rumble_effect(&mut self.gilrs, true);
			self.controllers.push(ControllerState {
				gamepad: id,
				buttons: constants::Buttons::empty(),
				left_trigger: 0,
				right_trigger: 0,
				left_thumb: (0, 0),
				right_thumb: (0, 0),
				soft: (false, soft.clone()),
				hard: (false, hard.clone()),
			});

			let gamepad = self.gilrs.gamepad(id);
			print!(
				"[gilrsmod]   - {i} - [{}: {}]",
				gamepad.id(),
				gamepad.name(),
			);
			if gamepad.is_ff_supported() {
				print!(" (has rumble)");
				soft.add_gamepad(&gamepad).unwrap();
				hard.add_gamepad(&gamepad).unwrap();
			}
			println!();
		}

		let mut new = HashSet::with_capacity(constants::XUSER_MAX_COUNT as usize);
		for (i, cont) in self.controllers.iter().enumerate() {
			new.insert((i, cont.gamepad));
		}

		(old, new)
	}
}

pub struct ControllerState {
	gamepad: GamepadId,
	buttons: Buttons,
	left_trigger: u8,
	right_trigger: u8,
	left_thumb: (i16, i16),
	right_thumb: (i16, i16),
	soft: (bool, Effect),
	hard: (bool, Effect),
}

pub static DATA: LazyLock<Mutex<Data>> = LazyLock::new(|| {
	Mutex::new(Data {
		gilrs: GilrsBuilder::new().build().unwrap(),
		controllers: ArrayVec::new_const(),
	})
});

pub fn get_time(_: State) -> f64 {
	0.0 // todo
}

macro_rules! dispatch_hook {
	(drop($drop:expr), $lua:ident.$hook:literal: $n:expr => $body:expr) => {{
		$lua.push_globals(); // 0 -> 1
		$lua.get_field(-1, lstr!("hook")); // 1 -> 2
		$lua.get_field(-1, lstr!("Run")); // 2 -> 3

		$lua.push_string($hook); // 3 -> 4
		$body // 4 -> n+4

		if $lua.pcall($n as i32 + 1, 0, 0) == ::gmod::lua::LUA_OK { // n+4 -> 2
			$lua.pop_n(2); // 2 -> 0
		} else {
			println!("[gilrsmod] error executing xinput hook {}: {}", $hook, $lua.dump_val(-1));

			// error path, instead n+4 -> 3
			let err = if let Some(err) = $lua.get_string(-1) {
				err.to_string()
			} else {
				format!("xinput hook \"{}\" failed with an error that could not be converted to a string", $hook)
			};
			$lua.pop_n(3); // 3 -> 0
			drop($drop); // drop mutex guards n stuff
			$lua.error(err);
		}
	}};
	(button drop($drop:expr), $lua:ident.$hook:literal: ($i:expr, $buttons:expr, $when:expr)) => {
		dispatch_hook!(drop($drop), $lua.$hook: 3 => {
			$lua.push_integer($i as isize); // 0 -> 1
			$lua.push_integer($buttons.bits() as isize); // 1 -> 2
			$lua.push_number($when); // 2 -> 3
		})
	};
	(trigger drop($drop:expr), $lua:ident.$hook:literal: ($i:expr, $value:expr, $right:expr, $when:expr)) => {
		dispatch_hook!(drop($drop), $lua.$hook: 4 => {
			$lua.push_integer($i as isize); // 0 -> 1
			$lua.push_integer($value as isize); // 1 -> 2
			$lua.push_integer($right); // 2 -> 3
			$lua.push_number($when); // 3 -> 4
		})
	};
	(axis drop($drop:expr), $lua:ident.$hook:literal: ($i:expr, $x:expr, $y:expr, $right:expr, $when:expr)) => {
		dispatch_hook!(drop($drop), $lua.$hook: 5 => {
			$lua.push_integer($i as isize); // 0 -> 1
			$lua.push_integer($x as isize); // 1 -> 2
			$lua.push_integer($y as isize); // 2 -> 3
			$lua.push_integer($right); // 3 -> 4
			$lua.push_number($when); // 4 -> 5
		})
	};
	(statechange drop($drop:expr), $lua:ident.$hook:literal: ($i:expr, $when:expr)) => {
		dispatch_hook!(drop($drop), $lua.$hook: 2 => {
			$lua.push_integer($i as isize); // 0 -> 1
			$lua.push_number($when); // 1 -> 2
		})
	};
	(bulkstatechanges drop($drop:expr), $lua:ident: ($old:ident, $new:ident, $when:expr)) => {{
		for (i, _) in $old.difference(&$new) {
			dispatch_hook!(statechange drop($drop), $lua."xinputDisconnected": (*i, $when));
		}

		for (i, _) in $new.difference(&$old) {
			dispatch_hook!(statechange drop($drop), $lua."xinputConnected": (*i, $when));
		}
	}};
}

pub(crate) use dispatch_hook;

#[::gmod::gmod13_open]
fn gmod13_open(lua: State) -> i32 {
	// why is every function unsafe
	// oh.
	// wait.
	// State is a wrapper around a raw pointer public field...
	// ...
	// just make it private and State::new unsafe...?
	if !unsafe { lua.is_client() } {
		println!(
			"[gilrsmod] Augmented human C4-621—Raven. Is this correct? You...attempted to load gilrsmod outside the client? But how did you...? What were you thinking?! This is all very confusing... But thank you for participating."
		);

		return 0;
	}

	if ::std::fs::exists(constants::LOG_PATH).unwrap() {
		log::override_stdout(
			OpenOptions::new()
				.write(true)
				.open(constants::LOG_PATH)
				.unwrap(),
		);
	}

	LazyLock::force(&DATA);

	unsafe {
		let top = lua.get_top();

		lua.push_globals(); // 0 -> 1

		{
			for (key, value) in constants::Buttons::iter_defined_names() {
				lua.push_integer(value.bits() as isize); // 1 -> 2
				lua.set_field(-2, ::std::ffi::CString::from_str(key).unwrap().into_raw()); // 2 -> 1
			}

			lua.create_table(0, library::FUNCTIONS.len() as i32); // 1 -> 2
			{
				for (key, value) in library::FUNCTIONS {
					lua.push_function(*value); // 2 -> 3
					lua.set_field(-2, *key); // 3 -> 2
				}
			}
			lua.set_field(-2, lstr!("xinput")); // 2 -> 1

			lua.get_field(-1, lstr!("hook")); // 1 -> 2
			lua.get_field(-1, lstr!("Add")); // 2 -> 3
			lua.push_string("Tick"); // 3 -> 4
			lua.push_string("xinputUpdateState"); // 4 -> 5
			lua.push_function(library::update_state); // 5 -> 6
			lua.call(3, 0); // 6 -> 2
			lua.pop(); // 2 -> 1
		}

		lua.pop(); // 1 -> 0

		assert_eq!(lua.get_top(), top);
	}

	println!("[gilrsmod] awawa!");

	let mut data = DATA.lock().unwrap();
	let (old, new) = data.update_controllers();
	unsafe { dispatch_hook!(bulkstatechanges drop(data), lua: (old, new, get_time(lua))) };

	0
}

#[::gmod::gmod13_close]
fn gmod13_close(_: State) -> i32 {
	println!("[gilrsmod] awawa...");

	log::restore_stdout();

	0
}
