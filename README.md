```bash
> what is this?

  fast unit conversion utility.
  works as cli and plain-text http service.
  built for scripts and terminal use.

> features?

  ✓ length, mass, data, time, and temperature conversions
  ✓ single command conversion output
  ✓ wttr-style plain-text http endpoint
  ✓ zero accounts, keys, or external services

> usage?

  unit <value> <from> <to>
  unit list
  unit serve <port>

> examples?

  unit 10 km mi
  unit 32 f c
  curl http://127.0.0.1:4174/32/f/c

> stack?

  rust · tokio · axum

> run?

  cargo run -- 10 km mi
  cargo run -- serve 4174

> test?

  cargo test

> links?

  https://github.com/keypad/unit
```
