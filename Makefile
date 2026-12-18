.PHONY: build test demo grafico serve assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1739 demo
grafico: build
	./bin/ara1739 grafico assets/grafico.svg
serve: build
	./bin/ara1739 serve
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1739 grafico /tmp/ara1739-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1739-grafico-check.svg
	./bin/ara1739 demo > /dev/null
	./bin/ara1739 analyze exemplo/saques.json > /dev/null
clean:
	cargo clean
