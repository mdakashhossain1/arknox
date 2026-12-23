# Arknox API

Rust, [Loco](https://loco.rs) on Axum, SeaORM and PostgreSQL. How to run it, its settings and
the timed commands are in [`../../README.md`](../../README.md); the rules of each service are
in [`docs/specs`](../../../docs/specs).

```sh
cargo run -- start --server-and-worker   # http://127.0.0.1:5150
cargo run -- task                        # lists the tasks
cargo run -- routes                      # lists the routes
```

`cargo loco` is not set up in this repository; use `cargo run --`.
