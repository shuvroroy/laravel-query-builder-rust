# Changelog

## Unreleased

- Rename the Cargo package to `spatie-laravel-query-builder`, retaining `spatie_query_builder` imports and `publish = false`.
- Preserve callback list/object structure while recursively removing ignored values; accumulate repeated ignore calls and normalize boolean strings consistently.
- Skip empty and malformed text-list members instead of broadening searches.
- Add `unset_default`, application-owned default sort descriptors and default descending direction.
- Add environment-backed typed configuration and allowlisted snake-case field conversion.
- Support independently configured query clones without requiring model types to implement `Clone`.
- Leave database-driver selection to the application and verify a custom model's table and named connection.
- Replace the bundled framework stand-in with real `laravel-rust` 0.1.0 queries, models, relations, HTTP requests, migrations and pagination.
- Make retrieval asynchronous and expose native typed relation callbacks.
- Limit sparse SQL projection to table queries; remove emulated soft deletes.
- Test the integration against real SQLite and Laravel HTTP dispatch.
- Raise the minimum Rust version to 1.99. Keep crates.io publishing disabled.
