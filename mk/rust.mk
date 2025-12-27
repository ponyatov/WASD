RTARGET = armv7-unknown-linux-gnueabihf

$(RUSTUP) $(CARGO):
	curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
	rustup target add armv7-unknown-linux-gnueabihf

raspbian:
	sudo apt install rustup
	rustup default stable
	rustup show
