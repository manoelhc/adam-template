# Contributing to adam-template

Thank you for your interest in contributing to adam-template!

## Development Setup

1. **Install Rust**
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

2. **Install Development Tools**
   ```bash
   make install-tools
   ```

3. **Setup Pre-commit Hooks**
   ```bash
   make setup-hooks
   ```

4. **Start Dependencies**
   ```bash
   make docker-up
   ```

## Development Workflow

### Running the Application

```bash
# Run in development mode
make run

# Run with auto-reload
make dev
```

### Testing

```bash
# Run all tests
make test

# Run tests with output
cargo test -- --nocapture
```

### Code Quality

Before submitting a pull request, ensure your code passes all checks:

```bash
# Run all CI checks locally
make ci

# Or run individually
make format      # Format code
make lint        # Run clippy
make test        # Run tests
```

## Making Changes

1. **Create a Branch**
   ```bash
   git checkout -b feature/your-feature-name
   ```

2. **Make Your Changes**
   - Write clear, concise commit messages
   - Add tests for new functionality
   - Update documentation as needed

3. **Test Your Changes**
   ```bash
   make ci
   ```

4. **Submit a Pull Request**
   - Provide a clear description of the changes
   - Reference any related issues
   - Ensure all CI checks pass

## Code Style

- Follow Rust standard naming conventions
- Use `cargo fmt` to format code
- Address all `cargo clippy` warnings
- Write meaningful comments for complex logic
- Keep functions focused and concise

## Testing Guidelines

- Write unit tests for new functionality
- Place tests in separate files under `tests/`
- Use descriptive test names
- Test both success and error cases

## Documentation

- Update README.md for significant changes
- Document public APIs with doc comments
- Include examples in doc comments where appropriate
- Keep the API documentation up to date

## Database Migrations

When adding or modifying database schemas:

1. Create a new migration:
   ```bash
   sqlx migrate add <migration_name>
   ```

2. Write both up and down migrations
3. Test migrations locally
4. Update models accordingly

## Questions?

Feel free to open an issue for:
- Bug reports
- Feature requests
- Questions about the codebase
- Suggestions for improvements

Thank you for contributing!
