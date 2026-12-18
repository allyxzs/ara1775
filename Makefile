.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1775 demo
serve: build
	./bin/ara1775 serve
grafico: build
	./bin/ara1775 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1775 grafico /tmp/ara1775-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1775-grafico-check.svg
	./bin/ara1775 demo > /dev/null
	./bin/ara1775 plan exemplo/race.json > /dev/null
clean:
	cargo clean
