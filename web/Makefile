all: fix test audit build

# Install dependencies
install:
ifdef CI
	cd .. && npm ci --ignore-scripts
else
	cd .. && npm install --ignore-scripts
endif
	make -C ../ts build

# Make formatting and linting fixes
fix: install
	npm run fix

# Run linting checks
lint: install
	npm run lint
	npm run typecheck

# Run tests
test: install
	npm run test

# Install playwright with chromium
playwright: install
	npx playwright install --with-deps chromium

# Run end-to-end tests
e2e: playwright build
	cargo build -p stencila-cli
	npm run e2e

# Run watch
run: install
	npm start

# List outdated dependencies
outdated: install
	npm outdated

# Audit dependencies
audit: install
	npm run unused
	cd .. && npm run audit

# Build the distribution
build: install
	npm run build

# Clean up development artifacts
clean:
	rm -rf dist
	mkdir dist
	@printf '# Ignore everything in this folder (except this file)\n# to ensure that the folder exists in the repo so that it\n# is available for embedding in the Rust CLI\n*\n!.gitignore\n' > dist/.gitignore
