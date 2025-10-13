# Release Process

This document explains the automated release process for adam-template.

## Overview

The project uses automated semantic versioning and releases based on [Conventional Commits](https://www.conventionalcommits.org/). Every push to the `main` branch triggers the release workflow.

## Conventional Commits

All commit messages must follow the Conventional Commits specification:

```
<type>(<scope>): <subject>

[optional body]

[optional footer(s)]
```

### Commit Types and Version Impact

| Type | Description | Version Bump | Example |
|------|-------------|--------------|---------|
| `feat` | New feature | Minor (1.0.0 → 1.1.0) | `feat(api): add user profile endpoint` |
| `fix` | Bug fix | Patch (1.0.0 → 1.0.1) | `fix(redis): resolve connection timeout` |
| `perf` | Performance improvement | Patch | `perf(db): optimize query performance` |
| `docs` | Documentation changes | Patch | `docs: update API documentation` |
| `style` | Code style changes | Patch | `style: format code with rustfmt` |
| `refactor` | Code refactoring | Patch | `refactor(handlers): simplify error handling` |
| `test` | Test changes | Patch | `test: add integration tests for cache` |
| `build` | Build system changes | Patch | `build(deps): update axum to 0.8` |
| `ci` | CI/CD changes | Patch | `ci: add release workflow` |
| `chore` | Other changes | Patch | `chore: update .gitignore` |
| `!` or `BREAKING CHANGE` | Breaking change | Major (1.0.0 → 2.0.0) | `feat(api)!: change response format` |

### Examples

**Adding a new feature:**
```bash
git commit -m "feat(auth): add OAuth2 support"
```

**Fixing a bug:**
```bash
git commit -m "fix(postgres): handle connection pool exhaustion"
```

**Breaking change:**
```bash
git commit -m "feat(api)!: change user endpoint response format

BREAKING CHANGE: User endpoint now returns snake_case instead of camelCase"
```

**Multiple changes:**
```bash
git commit -m "feat(api): add health metrics endpoint

- Add /metrics endpoint for Prometheus
- Include database connection status
- Include Redis connection status"
```

## Release Workflow

### What Happens Automatically

1. **Commit Analysis**: The workflow analyzes all commits since the last release
2. **Version Calculation**: Determines the next version based on commit types
3. **Changelog Generation**: Creates/updates CHANGELOG.md with release notes
4. **Tag Creation**: Creates a git tag (e.g., v1.2.3)
5. **GitHub Release**: Creates a GitHub release with the changelog
6. **Docker Build**: Builds and pushes Docker images to GitHub Container Registry

### Workflow Trigger

The release workflow runs automatically on every push to `main`:

```yaml
on:
  push:
    branches:
      - main
```

### Skip Release

To skip the release process (e.g., for documentation updates), add `[skip ci]` to your commit message:

```bash
git commit -m "docs: fix typo [skip ci]"
```

## Docker Images

### Image Tags

Docker images are published to `ghcr.io/manoelhc/adam-template` with multiple tags:

- `latest` - Always points to the latest release
- `1.2.3` - Specific version (immutable)
- `1.2` - Latest patch version of 1.2.x
- `1` - Latest minor version of 1.x

### Using Docker Images

```bash
# Pull latest
docker pull ghcr.io/manoelhc/adam-template:latest

# Pull specific version
docker pull ghcr.io/manoelhc/adam-template:1.2.3

# Run
docker run -d \
  -p 3000:3000 \
  -e DATABASE_URL=postgres://localhost/db \
  -e REDIS_URL=redis://localhost:6379 \
  ghcr.io/manoelhc/adam-template:latest
```

## Manual Release Process

While releases are automated, you can manually trigger actions if needed:

### View Latest Release

```bash
gh release view
```

### List All Releases

```bash
gh release list
```

### View Release Notes

```bash
gh release view v1.2.3
```

## Pre-commit Hooks

The project includes pre-commit hooks that validate commit messages:

### Install Hooks

```bash
pre-commit install --hook-type commit-msg
```

### Test Hook

```bash
echo "test: add new test" | pre-commit run conventional-pre-commit --hook-stage commit-msg
```

### Bypass Hook (Not Recommended)

```bash
git commit --no-verify -m "emergency fix"
```

## Troubleshooting

### "Commit message does not follow Conventional Commits"

Your commit message doesn't follow the required format. Use one of the valid types and format:

```bash
# Bad
git commit -m "updated readme"

# Good
git commit -m "docs: update README with examples"
```

### "No release published"

This happens when:
- No commits since last release follow Conventional Commits
- Only non-releasable types (like `chore`, `ci`) since last release
- Commit message contains `[skip ci]`

### Release Failed

Check the GitHub Actions logs:
1. Go to Actions tab in GitHub
2. Click on the failed "Release" workflow
3. Review the logs for errors

Common issues:
- Invalid conventional commit format
- GITHUB_TOKEN permissions
- Docker build failures

## Best Practices

1. **Write Clear Commit Messages**: Include context and reasoning
2. **Use Scopes**: Help organize changes (`feat(api)`, `fix(db)`)
3. **Reference Issues**: Include issue numbers in commit body
4. **Breaking Changes**: Always document in commit footer
5. **Atomic Commits**: One logical change per commit
6. **Test Before Merge**: Ensure CI passes before merging to main

## Resources

- [Conventional Commits Specification](https://www.conventionalcommits.org/)
- [Semantic Versioning](https://semver.org/)
- [semantic-release Documentation](https://semantic-release.gitbook.io/)
- [GitHub Container Registry](https://docs.github.com/en/packages/working-with-a-github-packages-registry/working-with-the-container-registry)
