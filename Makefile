.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1811 demo
serve: build
	./bin/ara1811 serve
grafico: build
	./bin/ara1811 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1811 grafico /tmp/ara1811-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1811-grafico-check.svg
	./bin/ara1811 demo > /dev/null
	./bin/ara1811 compare exemplo/traslados.json > /dev/null
clean:
	cargo clean
