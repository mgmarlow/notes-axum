.PHONY: run build seed migrate clean setup install

install:
	cargo install diesel_cli --no-default-features --features sqlite

setup:
	mkdir -p db
	$(MAKE) migrate
	$(MAKE) seed
	@echo "Setup complete! Run 'make run' to start the server."

run:
	cargo run

build:
	cargo build --release

seed:
	sqlite3 db/database.db < db/seed.sql

migrate:
	diesel migration run

clean:
	cargo clean
	rm -f db/database.db
