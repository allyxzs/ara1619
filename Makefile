.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1619 demo
serve: build
	./bin/ara1619 serve
grafico: build
	./bin/ara1619 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1619 grafico /tmp/ara1619-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1619-grafico-check.svg
	./bin/ara1619 demo > /dev/null
	./bin/ara1619 analyze exemplo/energia.json > /dev/null
clean:
	cargo clean
