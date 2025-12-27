.PHONY : install update ref gz
install: $(WS)_install doc ref gz
	$(MAKE) update
update : $(WS)_update
ref    : $(RF)
gz     : $(GZ)

Debian_install:
Debian_update: apt.$(WS)
	sudo apt update
	sudo apt install -uy `cat apt.$(WS)` $(APT)

Raspbian_install:
	sudo apt install rustup
	rustup default stable
Raspbian_update: apt.$(WS)
	sudo apt update
	sudo apt install -uy `cat apt.$(WS)` $(APT)
