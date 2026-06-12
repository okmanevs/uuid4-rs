# uuid4-rs

Dependency-free UUID v4 generator and validator. Reads `/dev/urandom` when present; otherwise mixes time, process, and address entropy. Prints lowercase by default.

```sh
cargo run -- --count 2
```

```text
3f2504e0-4f89-41d3-9a0c-0305e82c3301
9c858901-8a57-4791-81fe-4c455b099bc9
```

`--validate` checks canonical version 4 input. `--csv` adds an index column.
