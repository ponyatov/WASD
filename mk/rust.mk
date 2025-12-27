RTARGET = armv7-unknown-linux-gnueabihf
# aarch64-unknown-linux-gnu
# arm-unknown-linux-gnueabihf

$(RUSTUP) $(CARGO):
#	curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
#	rustup target add armv7-unknown-linux-gnueabihf
	sudo apt install rustup
	rustup default stable
