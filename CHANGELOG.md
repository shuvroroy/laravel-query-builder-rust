# Changelog

## Unreleased

- Replace the bundled framework stand-in with real `laravel-rust` 0.1.0 queries, models, relations, HTTP requests, migrations and pagination.
- Make retrieval asynchronous and expose native typed relation callbacks.
- Limit sparse SQL projection to table queries; remove emulated soft deletes.
- Test the integration against real SQLite and Laravel HTTP dispatch.
- Raise the minimum Rust version to 1.99. Keep this repository and its docs private and unpublished.
