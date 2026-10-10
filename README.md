# cjson

**cjson (Const JSON)**: Compile-time json serialization library for rust.

## Fuzz compiling

Before fuzz compiling, `./fuzz-tests/tests/` must exist as a directory.

### memfs

It's recommended to mount a memfs on it because it will be written constantly during the fuzz compiling.

On MacOS, do this:

```sh
mkdir -p ./fuzz-tests/tests && sudo mount_tmpfs ./fuzz-tests/tests
```

After fuzz compiling, you can unmount the memfs.

```sh
sudo umount ./fuzz-tests/tests
```

### Run the fuzz compiling

```sh
cargo fuzz run json-write

# Increase the memory limit to 4GB
cargo fuzz run json-write -- -rss_limit_mb=4096

# Continue with failures
cargo fuzz run json-write -- -ignore_crashes=1
```

The program will on run `cargo clean -p cjson-fuzz-tests` on every 256 fuzz tests so your `target/` folder won't bloat.
