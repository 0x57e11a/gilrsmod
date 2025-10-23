use {
	crate::{DATA, constants, dispatch_hook, get_time},
	::core::mem::replace,
	::gilrs::{Axis, Button, EventType, PowerInfo, ff::Effect},
	::gmod::{
		lua::{LuaString, State},
		lua_string as lstr,
	},
};

// here for consistency, even though not having it would work fine
macro_rules! check_controller_index {
	($lua:ident, $ci:ident) => {
		if $ci >= $crate::constants::XUSER_MAX_COUNT {
			unsafe {
				$lua.error(format!(
					"invalid controller index {} (must be between 0 and {} inclusive)",
					$ci,
					$crate::constants::XUSER_MAX_COUNT - 1
				));
			}
		}
	};
}

fn amap(value: f32, imin: f32, imax: f32, omin: f32, omax: f32) -> f32 {
	omin + (value - imin) * (omax - omin) / (imax - imin)
}

fn deadzone(value: f32, deadzone: f32) -> f32 {
	if value.abs() < deadzone {
		0.0
	} else if value < 0.0 {
		amap(value, -deadzone, -1.0, 0.0, -1.0)
	} else {
		amap(value, deadzone, 1.0, 0.0, 1.0)
	}
}

unsafe fn err(lua: State, err: &str) -> i32 {
	unsafe {
		lua.push_boolean(false);
		lua.push_string(err);
	}
	2
}

pub unsafe extern "C-unwind" fn update_state(lua: State) -> i32 {
	let mut data = DATA.lock().unwrap();

	while let Some(ev) = data.gilrs.next_event() {
		let when = get_time(lua);
		match (ev.event, data.lookup(ev.id)) {
			(EventType::ButtonChanged(Button::LeftTrigger2, value, _), Some((i, cont))) => {
				let mapped = deadzone(
					amap(value, 0.0, 1.0, u8::MIN as f32, u8::MAX as f32),
					constants::TRIGGER_DEADZONE,
				) as u8;
				cont.left_trigger = mapped;
				unsafe {
					dispatch_hook!(trigger drop(data), lua."xinputTrigger": (i, cont.left_trigger, 0, when))
				};
			}
			(EventType::ButtonChanged(Button::RightTrigger2, value, _), Some((i, cont))) => {
				let mapped = deadzone(
					amap(value, 0.0, 1.0, u8::MIN as f32, u8::MAX as f32),
					constants::TRIGGER_DEADZONE,
				) as u8;
				cont.right_trigger = mapped;
				unsafe {
					dispatch_hook!(trigger drop(data), lua."xinputTrigger": (i, cont.right_trigger, 1, when))
				};
			}
			(EventType::ButtonPressed(button, _), Some((i, cont))) => {
				let buttons = button.into();
				cont.buttons.insert(buttons);
				if !buttons.is_empty() {
					unsafe {
						dispatch_hook!(button drop(data), lua."xinputPressed": (i, buttons, when))
					};
				}
			}
			(EventType::ButtonReleased(button, _), Some((i, cont))) => {
				let buttons = button.into();
				cont.buttons.remove(buttons);
				if !buttons.is_empty() {
					unsafe {
						dispatch_hook!(button drop(data), lua."xinputReleased": (i, buttons, when))
					};
				}
			}
			(EventType::AxisChanged(axis, value, _), Some((i, cont))) => match axis {
				Axis::LeftStickX | Axis::LeftStickY => {
					let mapped = deadzone(
						amap(value, -1.0, 1.0, i16::MIN as f32, i16::MAX as f32),
						constants::STICK_DEADZONE,
					) as i16;
					if axis == Axis::LeftStickX {
						cont.left_thumb.0 = mapped;
					} else {
						cont.left_thumb.1 = mapped;
					}
					unsafe {
						dispatch_hook!(axis drop(data), lua."xinputStick": (i, cont.left_thumb.0, cont.left_thumb.1, 0, when))
					};
				}
				Axis::RightStickX | Axis::RightStickY => {
					let mapped = deadzone(
						amap(value, -1.0, 1.0, i16::MIN as f32, i16::MAX as f32),
						constants::STICK_DEADZONE,
					) as i16;
					if axis == Axis::RightStickX {
						cont.right_thumb.0 = mapped;
					} else {
						cont.right_thumb.1 = mapped;
					}
					unsafe {
						dispatch_hook!(axis drop(data), lua."xinputStick": (i, cont.right_thumb.0, cont.right_thumb.1, 1, when))
					};
				}
				_ => {}
			},
			(EventType::Connected, Some(_)) => {
				println!(
					"[gilrsmod] dazed and confused, but trying to continue (somehow a controller that was already connected was connected again)"
				);
				let (old, new) = data.update_controllers();
				unsafe { dispatch_hook!(bulkstatechanges drop(data), lua: (old, new, when)) };
			}
			(EventType::Connected, None) => {
				let gamepad = data.gilrs.gamepad(ev.id);
				if data.controllers.remaining_capacity() > 0 {
					println!(
						"[gilrsmod] controller [{}: {}] connected (slot {})",
						gamepad.id(),
						gamepad.name(),
						data.controllers.len(),
					);
					// unsafe {
					// 	dispatch_hook!(statechange drop(data), lua."xinputConnected": (data.controllers.len(), when))
					// };
				} else {
					let gamepad = data.gilrs.gamepad(ev.id);
					println!(
						"[gilrsmod] controller [{}: {}] connected (all {} slots are full)",
						gamepad.id(),
						gamepad.name(),
						constants::XUSER_MAX_COUNT,
					);
				}
				let (old, new) = data.update_controllers();
				unsafe { dispatch_hook!(bulkstatechanges drop(data), lua: (old, new, when)) };
			}
			(EventType::Disconnected, Some((i, _))) => {
				let gamepad = data.gilrs.gamepad(ev.id);
				println!(
					"[gilrsmod] controller [{}: {}] disconnected (was slot {})",
					ev.id,
					gamepad.name(),
					i,
				);
				// unsafe {
				// 	dispatch_hook!(statechange drop(data), lua."xinputDisconnected": (i, when))
				// };
				let (old, new) = data.update_controllers();
				unsafe { dispatch_hook!(bulkstatechanges drop(data), lua: (old, new, when)) };
			}
			(EventType::Disconnected, None) => {
				let gamepad = data.gilrs.gamepad(ev.id);
				println!(
					"[gilrsmod] controller [{}: {}] disconnected (was not connected to a slot)",
					ev.id,
					gamepad.name()
				);
				let (old, new) = data.update_controllers();
				unsafe { dispatch_hook!(bulkstatechanges drop(data), lua: (old, new, when)) };
			}
			_ => {}
		};
	}

	0
}

pub unsafe extern "C-unwind" fn get_state(lua: State) -> i32 {
	let controller = unsafe { lua.check_integer(1) };
	check_controller_index!(lua, controller);

	let data = DATA.lock().unwrap();
	let Some(cont) = data.controllers.get(controller as usize) else {
		unsafe { lua.push_boolean(false) };
		return 1;
	};

	unsafe {
		lua.create_table(0, 7);
		for (key, value) in [
			(lstr!("wButtons"), cont.buttons.bits() as isize),
			(lstr!("bLeftTrigger"), cont.left_trigger as isize),
			(lstr!("bRightTrigger"), cont.right_trigger as isize),
			(lstr!("sThumbLX"), cont.left_thumb.0 as isize),
			(lstr!("sThumbLY"), cont.left_thumb.1 as isize),
			(lstr!("sThumbRX"), cont.right_thumb.0 as isize),
			(lstr!("sThumbRY"), cont.right_thumb.1 as isize),
		] {
			lua.push_integer(value);
			lua.set_field(-2, key);
		}
	}

	1
}

pub unsafe extern "C-unwind" fn get_button(lua: State) -> i32 {
	let controller = unsafe { lua.check_integer(1) };
	let query = constants::Buttons::from_bits_truncate(unsafe { lua.check_integer(2) } as u16);
	check_controller_index!(lua, controller);

	let data = DATA.lock().unwrap();
	let pressed = data
		.controllers
		.get(controller as usize)
		.map_or(constants::Buttons::empty(), |cont| cont.buttons);

	unsafe { lua.push_boolean(!pressed.intersection(query).is_empty()) };
	1
}

pub unsafe extern "C-unwind" fn get_trigger(lua: State) -> i32 {
	let controller = unsafe { lua.check_integer(1) };
	let right = unsafe { lua.check_integer(2) } != 0;
	check_controller_index!(lua, controller);

	let data = DATA.lock().unwrap();
	let z = data
		.controllers
		.get(controller as usize)
		.map_or(Default::default(), |cont| {
			if right {
				cont.right_trigger
			} else {
				cont.left_trigger
			}
		});

	unsafe { lua.push_integer(z as isize) };
	1
}

pub unsafe extern "C-unwind" fn get_stick(lua: State) -> i32 {
	let controller = unsafe { lua.check_integer(1) };
	let right = unsafe { lua.check_integer(2) } != 0;
	check_controller_index!(lua, controller);

	let data = DATA.lock().unwrap();
	let (x, y) = data
		.controllers
		.get(controller as usize)
		.map_or(Default::default(), |cont| {
			if right {
				cont.right_thumb
			} else {
				cont.left_thumb
			}
		});

	unsafe {
		lua.push_integer(x as isize);
		lua.push_integer(y as isize);
	}
	2
}

pub unsafe extern "C-unwind" fn get_battery_level(lua: State) -> i32 {
	let controller = unsafe { lua.check_integer(1) };
	check_controller_index!(lua, controller);

	let data = DATA.lock().unwrap();
	let Some(cont) = data.controllers.get(controller as usize) else {
		return unsafe { err(lua, "controller is not connected") };
	};

	let level = match data.gilrs.gamepad(cont.gamepad).power_info() {
		PowerInfo::Unknown => return unsafe { err(lua, "controller has unknown battery type") },
		PowerInfo::Wired => {
			return unsafe { err(lua, "controller is wired and does not have a battery level") };
		}
		PowerInfo::Discharging(charge) | PowerInfo::Charging(charge) => charge,
		PowerInfo::Charged => u8::MAX,
	};

	unsafe { lua.push_number(level as f64 / u8::MAX as f64) };
	// theoretically we'd push a nil and return 2, but the original implementation pushes a nil and returns 1, which. is only one return value
	// unsafe { lua.push_nil() };
	1
}

pub unsafe extern "C-unwind" fn get_controllers(lua: State) -> i32 {
	let data = DATA.lock().unwrap();

	unsafe {
		lua.create_table(0, data.controllers.len() as i32);
		for i in 0..data.controllers.len() {
			lua.push_integer(i as isize);
			lua.push_boolean(true);
			lua.set_table(-3);
		}
	}

	1
}

fn update_effect((on, effect): &mut (bool, Effect), value: f32) {
	if value >= 0.05 {
		effect.set_gain(value).unwrap();
		if !replace(on, true) {
			effect.play().unwrap();
		}
	} else if replace(on, false) {
		effect.stop().unwrap();
	}
}

pub unsafe extern "C-unwind" fn set_rumble(lua: State) -> i32 {
	let controller = unsafe { lua.check_integer(1) };
	let soft = unsafe { lua.check_number(2) };
	let hard = unsafe { lua.check_number(3) };
	check_controller_index!(lua, controller);

	let mut data = DATA.lock().unwrap();
	let Some(cont) = data.controllers.get_mut(controller as usize) else {
		return unsafe { err(lua, "controller is not connected") };
	};

	update_effect(&mut cont.soft, soft as f32);
	update_effect(&mut cont.hard, hard as f32);

	0
}

pub const FUNCTIONS: &[(LuaString, unsafe extern "C-unwind" fn(lua: State) -> i32)] = &[
	(lstr!("updateState"), update_state),
	(lstr!("getState"), get_state),
	(lstr!("getButton"), get_button),
	(lstr!("getTrigger"), get_trigger),
	(lstr!("getStick"), get_stick),
	(lstr!("getBatteryLevel"), get_battery_level),
	(lstr!("getControllers"), get_controllers),
	(lstr!("setRumble"), set_rumble),
];
