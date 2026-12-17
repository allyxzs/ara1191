.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1191 demo
serve: build
	./bin/ara1191 serve
grafico: build
	./bin/ara1191 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1191 grafico /tmp/ara1191-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1191-grafico-check.svg
	./bin/ara1191 demo > /dev/null
	./bin/ara1191 assess exemplo/pilares.json > /dev/null
clean:
	cargo clean
