# mem_rust

A small async echo TCP server built with [tokio](https://tokio.rs), used for testing a local qwen4 model.

## Usage

```sh
cargo run            # listens on 127.0.0.1:7878
cargo run -- 0.0.0.0:9000   # custom address
```

## Test it

```sh
nc 127.0.0.1 7878
hello
```

Each connection is handled in its own task and echoes everything it receives back until the client disconnects.