.PHONY: analyze assets book build-site serve clean

WEEKS := 2025-04-08
OUTPUT_DIR := output

analyze:
	@for week in $(WEEKS); do \
		echo "Analyzing $$week..."; \
		cargo run -p tt-analyze --release -- --week $$week --output-dir $(OUTPUT_DIR); \
	done

assets: analyze
	@for week in $(WEEKS); do \
		echo "Copying assets for $$week..."; \
		rm -rf book/src/analyses/$$week/assets/charts; \
		mkdir -p book/src/analyses/$$week/assets/charts; \
		cp -R $(OUTPUT_DIR)/$$week/charts/. book/src/analyses/$$week/assets/charts/; \
	done

book: assets
	mdbook build book

build-site: book

serve: assets
	mdbook serve book

clean:
	cargo clean
	rm -rf $(OUTPUT_DIR) book/book
	@for week in $(WEEKS); do \
		rm -rf book/src/analyses/$$week/assets/charts; \
	done
