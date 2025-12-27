.PHONY: doc
doc:
	-rsync -r $(HOME)/metadoc/$(APP)/ doc/$(APP)/
	-rsync -r $(HOME)/metadoc/irust/ doc/irust/
	git add $@

.PHONY: doxy
doxy: .doxygen doc/DoxygenLayout.xml doc/logo.png doc
	rm -rf doc/html ; doxygen $< 1>/dev/null
