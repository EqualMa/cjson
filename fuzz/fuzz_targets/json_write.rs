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

const RUST_MIN_STACK: &str = "67108864"; // 64 MB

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

fn my_fuzz_target(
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

        panic!("error with {status}; code:\n{code}")
    }
}

#[derive(Debug)]
enum RawInput {
    Valid(Input),
    Reject(std::io::Error),
}

impl<'a> Arbitrary<'a> for RawInput {
    fn arbitrary(u: &mut arbitrary::Unstructured<'a>) -> arbitrary::Result<Self> {
        let u = std::mem::replace(u, arbitrary::Unstructured::new(&[]));
        Self::arbitrary_take_rest(u)
    }

    fn arbitrary_take_rest(u: arbitrary::Unstructured<'a>) -> arbitrary::Result<Self> {
        let input = u.take_rest();

        Ok(match ::borsh::from_slice::<Input>(input) {
            Ok(v) => Self::Valid(v),
            Err(e) => Self::Reject(e),
        })
    }
}

fuzz_target!(|input: RawInput| -> libfuzzer_sys::Corpus {
    let RawInput::Valid(input) = input else {
        eprintln!("rejecting invalid input");
        return libfuzzer_sys::Corpus::Reject;
    };
    eprintln!("got valid input");
    my_fuzz_target(input);
    libfuzzer_sys::Corpus::Keep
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

fuzz_mutator!(|data: &mut [u8], size: usize, max_size: usize, seed: u32| {
    let seed: u64 = seed.into();

    match my_fuzz_mutator(data, size, max_size, seed) {
        Ok(new_size) => return new_size,
        Err(e) => eprintln!("failed to run fuzz_mutator: {e:#}"),
    }

    fuzzer_mutate(data, size, max_size)
});

enum FuzzMutatorError {
    Mutate(mutatis::Error),
    Serialize(::std::io::Error),
}

impl std::fmt::Display for FuzzMutatorError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Mutate(e) => write!(f, "failed to mutate: {e}"),
            Self::Serialize(e) => write!(f, "failed to serialize: {e}"),
        }
    }
}

impl From<::std::io::Error> for FuzzMutatorError {
    fn from(v: ::std::io::Error) -> Self {
        Self::Serialize(v)
    }
}

impl From<mutatis::Error> for FuzzMutatorError {
    fn from(v: mutatis::Error) -> Self {
        Self::Mutate(v)
    }
}

fn my_fuzz_mutator(
    data: &mut [u8],
    size: usize,
    max_size: usize,
    seed: u64,
) -> Result<usize, FuzzMutatorError> {
    let mut session = mutatis::Session::new()
        // Use the given mutation seed.
        .seed(seed)
        // Only perform shrinking mutations if the max result size is less than
        // the input size.
        .shrink(max_size < size);

    let input = match ::borsh::from_slice::<Input>(&data[..size]) {
        Ok(mut input) => {
            eprintln!("mutating old input");
            () = session.mutate(&mut input)?;
            input
        }
        Err(e) => {
            eprintln!("generating new input because we failed to deserialize input: {e}");
            let json_write_source = session.generate()?;
            Input {
                seed,
                json_write_source,
            }
        }
    };

    let mut data: &mut [u8] = &mut data[..max_size];
    () = ::borsh::to_writer::<Input, &mut &mut [u8]>(&mut data, &input)?;
    let new_size = max_size - data.len();

    assert_eq!(new_size, ::borsh::to_vec(&input).unwrap().len());

    Ok(new_size)
}
