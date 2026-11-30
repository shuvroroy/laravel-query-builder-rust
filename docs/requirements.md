---
title: Requirements
weight: 3
---

Requires Rust 1.99 or newer, edition 2024, and `laravel-rust` 0.1.0. The application selects the database driver through Laravel's features. A C compiler is required when selecting bundled SQLite. Database work runs asynchronously inside Laravel's application context.

SQLite is the verified database. The crate is installed from Git and is not published to crates.io.
