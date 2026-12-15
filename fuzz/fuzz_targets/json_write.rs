#![no_main]

use std::{
    ffi::OsString,
    io::Write,
    path::Path,
    process::{Command, Stdio},
    sync::LazyLock,
};

use arbitrary::Arbitrary;
use cjson_fuzz::{
    fuzz_helpers::CargoTargetLock,
    json_write::{Sample, SampleMutator},
    macros::JsonWriteSource,
    program::NameLowercase,
};
use libfuzzer_sys::{fuzz_mutator, fuzz_target, fuzzer_mutate};
use mutatis::Mutate;

const RUST_MIN_STACK: &str = "16777216";

static CARGO_MANIFEST_DIR: LazyLock<OsString> =
    LazyLock::new(|| std::env::var_os("CARGO_MANIFEST_DIR").unwrap());

thread_local!(
    static KEEP_FILE: bool = std::env::var_os("CJSON_FUZZ_TEST_KEEP_FILE").is_some();
);

thread_local!(
    static NO_CAPTURE: bool = std::env::var_os("CJSON_FUZZ_TEST_CAPTURE").is_some_and(|v| v == "0");
);

thread_local!(
    static PATH: OsString = std::env::var_os("PATH").unwrap_or_default();
);

static CARGO_TARGET_LOCK: CargoTargetLock = CargoTargetLock::new();

#[derive(Debug, Arbitrary, Mutate, ::borsh::BorshSerialize, ::borsh::BorshDeserialize)]
struct Input {
    seed: u64,
    json_write_source: JsonWriteSource,
}

const LIMIT: usize = 2usize.pow(6);

fn gen_sample<'a>(
    name: &'a NameLowercase,
    json_write_source: &'a JsonWriteSource,
    session: &mut mutatis::Session,
) -> Sample<'a> {
    let mut sample_mutator = SampleMutator {
        name: &name,
        json_write_source: &json_write_source,
        limit: LIMIT,
    };
    let sample = session.generate_with(&mut sample_mutator).unwrap();

    sample
}

fn fuzz_target(
    Input {
        seed,
        json_write_source,
    }: Input,
) {
    let name = NameLowercase::my0testcase4json();
    let mut session = mutatis::Session::new().seed(seed);

    let sample = gen_sample(&name, &json_write_source, &mut session);

    test_sample(sample)
}

fn cmd_out(cmd: &mut Command) {
    if NO_CAPTURE.with(Clone::clone) {
        cmd.env("CARGO_TERM_COLOR", "always");
    } else {
        cmd.stdout(Stdio::null()).stderr(Stdio::null());
    }
}

fn test_sample(sample: Sample<'_>) {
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
        cmd.stdin(Stdio::null()).arg(file_path).env_clear();
        cmd_out(&mut cmd);
        PATH.with(|path| cmd.env("PATH", path));
        let status = cmd.status();
        if !status.as_ref().is_ok_and(|s| s.success()) {
            eprintln!("[warning] rustfmt failed with {status:?}")
        }
    }

    let lock_read_cargo_target = CARGO_TARGET_LOCK.hold(|| cargo_clean(workspace));

    let mut cmd = Command::new("cargo");
    cmd.stdin(Stdio::null())
        .arg("test")
        .arg("--package")
        .arg("cjson-fuzz-tests")
        .arg("--test")
        .arg(test_name)
        .arg("--release") // TODO: release only if stack overflow
        .arg("--")
        .arg("--nocapture")
        .env_clear()
        .env("RUST_MIN_STACK", RUST_MIN_STACK)
        .current_dir(workspace);
    cmd_out(&mut cmd);
    PATH.with(|path| cmd.env("PATH", path));

    let status = cmd.status().unwrap();

    drop(lock_read_cargo_target);

    if !status.success() {
        file.disable_cleanup(true);

        panic!("error with {status}\n{sample:#?}")
    }
}

fuzz_target!(|input: Input| fuzz_target(input));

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

fuzz_mutator!(|data: &mut [u8], size: usize, max_size: usize, seed: u32| {
    'err: {
        let mut input = match ::borsh::from_slice::<Input>(data) {
            Ok(v) => v,
            Err(_) => match Input::arbitrary(&mut arbitrary::Unstructured::new(data)) {
                Ok(v) => v,
                Err(_) => break 'err,
            },
        };

        let mut session = mutatis::Session::new()
            // Use the given mutation seed.
            .seed(seed.into())
            // Only perform shrinking mutations if the max result size is less than
            // the input size.
            .shrink(max_size < size);

        if session.mutate(&mut input).is_ok() {
            // Serialize the methods back into JSON.
            let mut data = &mut data[..max_size];
            if ::borsh::to_writer(&mut data, &input).is_ok() {
                return data.len();
            }
        }
    }

    fuzzer_mutate(data, size, max_size)
});
