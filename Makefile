# ARA 544 — Família
.PHONY: build test demo grafico serve assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara544 demo

grafico: build
	./bin/ara544 grafico assets/grafico.svg

serve: build
	./bin/ara544 serve

assets:
	python3 tools/make_assets.py

check: test build
	./bin/ara544 demo
	./bin/ara544 grafico /tmp/grafico-544.svg
	diff assets/grafico.svg /tmp/grafico-544.svg

clean:
	cargo clean
