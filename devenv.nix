{ pkgs, lib, config, inputs, ... }: rec {
	packages = with pkgs; [
		git
		# pkg-config
		udev
	];

	env.LD_LIBRARY_PATH = "${lib.makeLibraryPath packages}";

	languages.rust = {
		enable = true;
		channel = "nightly";
		version = "2025-05-20"; # see https://github.com/Hpmason/retour-rs/issues/69 (nice)
		components = [ "rustc" "cargo" "clippy" "rustfmt" "rust-analyzer" "rust-src" "miri" ];
	};
}
