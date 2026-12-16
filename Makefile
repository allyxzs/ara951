# ARA 951 — Destilação de Modelos
.PHONY: build test demo grafico serve assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara951 demo

grafico: build
	./bin/ara951 grafico assets/grafico.svg

serve: build
	./bin/ara951 serve

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara951 grafico /tmp/grafico-951.svg
	diff assets/grafico.svg /tmp/grafico-951.svg
	./bin/ara951 destilar exemplo/config.json > /dev/null

clean:
	cargo clean
