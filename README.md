# ELPIS-V

## Dependencies

### With Nix

run

```
nix develop
```

### Without Nix

install the following 3 tools through your package manager, or for rustup, the
official website, and for espup/espflash, through `cargo install [PACKAGE]
--locked`

- [rustup](https://rustup.rs)
- [espup](https://github.com/esp-rs/espup)
- [espflash](https://github.com/esp-rs/espflash)

since the esp-s3's architecture is not supported upstream, we
install the relevant toolchain by running:

```
espup install
```

then export the environment variables by running (in a POSIX-compliant shell):

```
. ~/export-esp.sh
```

## Flashing

the project is set up such that you flash it by simply running:

`cargo run --release`

make sure the esp32-s3 is plugged in
