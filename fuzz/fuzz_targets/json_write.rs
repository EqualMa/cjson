#![no_main]

use std::{
    ffi::OsString,
    io::Write,
    path::Path,
    process::{Command, Stdio},
    sync::LazyLock,
};

use cjson_fuzz::fuzz_helpers::CargoTargetLock;
use libfuzzer_sys::fuzz_target;

static CARGO_MANIFEST_DIR: LazyLock<OsString> =
    LazyLock::new(|| std::env::var_os("CARGO_MANIFEST_DIR").unwrap());

thread_local!(
    static KEEP_FILE: bool = std::env::var_os("CJSON_FUZZ_TEST_KEEP_FILE").is_some();
);

thread_local!(
    static PATH: OsString = std::env::var_os("PATH").unwrap_or_default();
);

static CARGO_TARGET_LOCK: CargoTargetLock = CargoTargetLock::new();

fuzz_target!(|sample: ::cjson_fuzz::json_write::Sample| {
    let code = sample.code_to_string();

    let mut file = tempfile::Builder::new()
        .prefix("test_")
        .suffix(".rs")
        .tempfile_in(Path::new(&*CARGO_MANIFEST_DIR).join("../fuzz-tests/tests"))
        .unwrap();

    file.disable_cleanup(KEEP_FILE.with(|v| *v));

    let workspace = Path::new(&*CARGO_MANIFEST_DIR).parent().unwrap();

    file.write_all(code.as_bytes()).unwrap();

    let file_path = file.path();

    let test_name = Path::new(file_path.file_name().unwrap()).with_extension("");

    {
        let mut cmd = Command::new("rustfmt");
        cmd.stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .arg(file_path)
            .env_clear();
        PATH.with(|path| cmd.env("PATH", path));
        let status = cmd.status();
        if !status.as_ref().is_ok_and(|s| s.success()) {
            eprintln!("[warning] rustfmt failed with {status:?}")
        }
    }

    let lock_read_cargo_target = CARGO_TARGET_LOCK.hold(|| cargo_clean(workspace));

    let mut cmd = Command::new("cargo");
    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .arg("test")
        .arg("--package")
        .arg("cjson-fuzz-tests")
        .arg("--test")
        .arg(test_name)
        .arg("--release") // TODO: release only if stack overflow
        .arg("--")
        .arg("--nocapture")
        .env_clear()
        .current_dir(workspace);
    PATH.with(|path| cmd.env("PATH", path));

    let status = cmd.status().unwrap();

    drop(lock_read_cargo_target);

    if !status.success() {
        file.disable_cleanup(true);

        panic!("error with {status}\n{sample:#?}")
    }
});

fn cargo_clean(workspace: impl AsRef<Path>) {
    let mut cmd = Command::new("cargo");
    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .arg("clean")
        .arg("--package")
        .arg("cjson-fuzz-tests")
        .arg("--release") // TODO: release only if stack overflow
        .env_clear()
        .current_dir(workspace);
    PATH.with(|path| cmd.env("PATH", path));

    let status = cmd.status();

    if !status.as_ref().is_ok_and(|s| s.success()) {
        eprintln!("[warning] cargo clean failed with {status:?}")
    }
}
