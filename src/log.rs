use {
	::core::{sync::atomic::AtomicBool, time::Duration},
	::std::{
		fs::File,
		io::Write,
		sync::{Arc, Mutex, TryLockError},
		thread::JoinHandle,
	},
};

static STDOUT_OVERRIDE_THREAD: Mutex<Option<JoinHandle<()>>> = Mutex::new(None);

static SHUTDOWN_FLAG: AtomicBool = AtomicBool::new(false);

pub fn override_stdout(mut to: File) {
	let mut join_handle = STDOUT_OVERRIDE_THREAD.lock().unwrap();

	if join_handle.is_some() {
		// We don't need to override twice
		return;
	}

	let output_buf = Arc::new(Mutex::new(Vec::new()));
	let output_buf_ref = output_buf.clone();

	// This is actually a really dumb implementation, but appears to be the only way, unfortunately.
	join_handle.replace(::std::thread::spawn(move || {
		loop {
			match output_buf.try_lock() {
				Ok(mut data) => {
					if !data.is_empty() {
						to.write_all(&data).unwrap();

						data.truncate(0);
					}
				}
				Err(TryLockError::Poisoned(err)) => panic!("{}", err),
				Err(TryLockError::WouldBlock) => {
					std::hint::spin_loop();
					std::thread::yield_now();
					continue;
				}
			}
			if SHUTDOWN_FLAG.load(::std::sync::atomic::Ordering::Relaxed) {
				break;
			}
			::std::thread::sleep(Duration::from_millis(250));
		}
	}));

	::std::io::set_output_capture(Some(output_buf_ref));
}

pub fn restore_stdout() {
	SHUTDOWN_FLAG.store(true, ::std::sync::atomic::Ordering::Release);

	if let Some(join_handle) = STDOUT_OVERRIDE_THREAD.lock().unwrap().take() {
		let _ = join_handle.join();
	}

	::std::io::set_output_capture(None); // TODO fix side effect
}
