.PHONY: ai tmp/$(APP).ai.md
ai: tmp/$(APP).ai.md
tmp/$(APP).ai.md: doc
	cat doc/ai.md doc/bib.md README.md doc/$(APP)/*.md $(R) > $@ ; touch $@
