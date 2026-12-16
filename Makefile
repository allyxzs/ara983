# ARA 983 — Previsão de Desastres
.PHONY: build test demo grafico serve assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara983 demo

grafico: build
	./bin/ara983 grafico assets/grafico.svg

serve: build
	./bin/ara983 serve

assets:
	python3 tools/make_assets.py

check: test
	cargo build --release
	./bin/ara983 grafico /tmp/ara983-grafico-check.svg
	diff assets/grafico.svg /tmp/ara983-grafico-check.svg
	./bin/ara983 demo > /dev/null
	./bin/ara983 alerta exemplo/sinais.json > /dev/null

clean:
	cargo clean
