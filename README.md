# mem_rust

A small async key-value TCP server built with [tokio](https://tokio.rs), used for testing a local qwen4 model.

## Usage

```sh
cargo run            # listens on 127.0.0.1:7878
cargo run -- 0.0.0.0:9000   # custom address
```

## Protocol

Send one command per line. Commands are space-separated and case-insensitive:

| Command | Response |
| --- | --- |
| `SET <key> <value>` | `+OK` |
| `GET <key>` | the value, or `(nil)` if the key is missing |
| `DEL <key>` | `:1` if the key was removed, `:0` otherwise |

Anything else replies with `-ERR <reason>`. The value in `SET` may contain
spaces — everything after the key is taken as the value.

## Test it

```sh
nc 127.0.0.1 7878
SET foo bar baz
+OK
GET foo
bar baz
DEL foo
:1
GET foo
(nil)
```

Each connection is handled in its own task against a shared in-memory store;
data is lost when the server restarts.