use ::gilrs::Button;

pub const STICK_DEADZONE: f32 = 0.1;
pub const TRIGGER_DEADZONE: f32 = 0.1;
pub const LOG_PATH: &str = "/tmp/gilrsmod-log";

pub const XUSER_MAX_COUNT: isize = 0x4;

::bitflags::bitflags! {
	#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
	pub struct Buttons: u16 {
		const XINPUT_GAMEPAD_DPAD_UP = 0x0001;
		const XINPUT_GAMEPAD_DPAD_DOWN = 0x0002;
		const XINPUT_GAMEPAD_DPAD_LEFT = 0x0004;
		const XINPUT_GAMEPAD_DPAD_RIGHT = 0x0008;
		const XINPUT_GAMEPAD_START = 0x0010;
		const XINPUT_GAMEPAD_BACK = 0x0020;
		const XINPUT_GAMEPAD_LEFT_THUMB = 0x0040;
		const XINPUT_GAMEPAD_RIGHT_THUMB = 0x0080;
		const XINPUT_GAMEPAD_LEFT_SHOULDER = 0x0100;
		const XINPUT_GAMEPAD_RIGHT_SHOULDER = 0x0200;
		const XINPUT_GAMEPAD_A = 0x1000;
		const XINPUT_GAMEPAD_B = 0x2000;
		const XINPUT_GAMEPAD_X = 0x4000;
		const XINPUT_GAMEPAD_Y = 0x8000;
	}
}

impl From<Button> for Buttons {
	fn from(button: Button) -> Self {
		match button {
			Button::DPadUp => Self::XINPUT_GAMEPAD_DPAD_UP,
			Button::DPadDown => Self::XINPUT_GAMEPAD_DPAD_DOWN,
			Button::DPadLeft => Self::XINPUT_GAMEPAD_DPAD_LEFT,
			Button::DPadRight => Self::XINPUT_GAMEPAD_DPAD_RIGHT,
			Button::Start => Self::XINPUT_GAMEPAD_START,
			Button::Select => Self::XINPUT_GAMEPAD_BACK,
			Button::LeftThumb => Self::XINPUT_GAMEPAD_LEFT_THUMB,
			Button::RightThumb => Self::XINPUT_GAMEPAD_RIGHT_THUMB,
			Button::LeftTrigger => Self::XINPUT_GAMEPAD_LEFT_SHOULDER,
			Button::RightTrigger => Self::XINPUT_GAMEPAD_RIGHT_SHOULDER,
			Button::South => Self::XINPUT_GAMEPAD_A,
			Button::East => Self::XINPUT_GAMEPAD_B,
			Button::West => Self::XINPUT_GAMEPAD_X,
			Button::North => Self::XINPUT_GAMEPAD_Y,
			_ => Self::empty(),
		}
	}
}
