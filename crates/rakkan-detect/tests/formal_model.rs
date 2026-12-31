//! The packet and the decoder against the Lean reference model in `formal/`: its vectors, and
//! the model itself, running, on random inputs. The model answers from definitions that its
//! theorems are about; that the Rust functions agree with it is tested here, not proven. See
//! `formal/README.md`.

use rakkan_detect::internals::Decoder;
use rakkan_format::{internals::packet_coded, Code};
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

/// Written by `bash formal/check.sh --update`.
const VECTORS: &str = include_str!("../../../test-vectors/packet_and_decode.txt");

const CODES: [(&str, Code, u32); 2] = [("plain", Code::Plain, 1), ("parity", Code::Parity, 3)];

/// The decoders for each code and each radius below half its minimum distance, where at most one
/// packet is in reach and the reliabilities `z` must not matter.
struct Decoders(Vec<(String, Decoder)>);

impl Decoders {
    fn new() -> Decoders {
        let mut all = Vec::new();
        for (name, code, max) in CODES {
            for t in 0..=max {
                all.push((format!("{name} {t}"), Decoder::new(code, t)));
            }
        }
        Decoders(all)
    }

    /// The answer of the Rust code to a request of the model (`formal/Main.lean`).
    fn answer(&self, request: &str, z: &[f64; 64]) -> String {
        let (kind, rest) = request.split_once(' ').expect("a request");
        let (setting, word) = rest.rsplit_once(' ').expect("a request");
        let word = u64::from_str_radix(word, 16).expect("a hexadecimal word");
        match kind {
            "packet" => {
                let (_, code, _) = CODES.iter().find(|c| c.0 == setting).expect("a code");
                let id = u32::try_from(word).expect("an ID");
                format!("{:016x}", packet_coded(id, *code))
            }
            "decode" => {
                let (_, d) = self.0.iter().find(|d| d.0 == setting).expect("a decoder");
                // A failed assertion or a wrong packet is an answer that the model never gives, so
                // that the caller reports it (and the random test reduces it first).
                let Ok(read) = std::panic::catch_unwind(|| d.decode(word, z)) else {
                    return "panicked".to_string();
                };
                match read {
                    Some((packet, flipped)) => {
                        let id = (packet >> 16) as u32;
                        if packet ^ flipped != word || packet != packet_coded(id, d.code()) {
                            return format!("packet {packet:016x}, flipped {flipped:016x}");
                        }
                        format!("{id:08x}")
                    }
                    None => "none".to_string(),
                }
            }
            _ => panic!("unknown request {request:?}"),
        }
    }
}

/// Properties: R1, R3, R4, R5
#[test]
fn packets_and_decoder_match_the_model_vectors() {
    let decoders = Decoders::new();
    let (mut packets, mut read, mut rejected) = (0, 0, 0);
    for line in VECTORS.lines().filter(|l| !l.starts_with('#')) {
        let (request, expected) = line.split_once(" = ").expect("a vector");
        assert_eq!(decoders.answer(request, &[1.0; 64]), expected, "{request}");
        match (request.starts_with("packet"), expected) {
            (true, _) => packets += 1,
            (false, "none") => rejected += 1,
            (false, _) => read += 1,
        }
    }
    // The vectors are complete. Change the numbers when the model prints others.
    assert_eq!((packets, read + rejected), (106, 238));
    assert!(read > 0 && rejected > 0);
}

/// A running `rakkan-model serve`.
struct Model {
    child: Child,
    input: ChildStdin,
    output: BufReader<ChildStdout>,
}

impl Model {
    fn start() -> Model {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../formal/.lake/build/bin/rakkan-model"
        );
        let mut child = Command::new(path)
            .arg("serve")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap_or_else(|e| panic!("{path}: {e}; build it with `lake build` in formal/"));
        let input = child.stdin.take().expect("a pipe");
        let output = BufReader::new(child.stdout.take().expect("a pipe"));
        Model {
            child,
            input,
            output,
        }
    }

    fn answer(&mut self, request: &str) -> String {
        writeln!(self.input, "{request}").expect("the model reads");
        let mut line = String::new();
        self.output.read_line(&mut line).expect("the model answers");
        assert!(line.ends_with('\n'), "the model stopped at {request:?}");
        line.trim_end().to_string()
    }
}

impl Drop for Model {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn xorshift32(x: &mut u32) -> u32 {
    *x ^= *x << 13;
    *x ^= *x >> 17;
    *x ^= *x << 5;
    *x
}

/// Clears bits of `id` and `errors` as long as `fails` still holds.
fn minimize(
    (mut id, mut errors): (u32, u64),
    mut fails: impl FnMut(u32, u64) -> bool,
) -> (u32, u64) {
    loop {
        let before = (id, errors);
        for k in 0..32 {
            let less = id & !(1 << k);
            if less != id && fails(less, errors) {
                id = less;
            }
        }
        for k in 0..64 {
            let less = errors & !(1 << k);
            if less != errors && fails(id, less) {
                errors = less;
            }
        }
        if (id, errors) == before {
            return before;
        }
    }
}

/// Random IDs with 0 to 7 wrong bits and random reliabilities, against the running model, for
/// every code and radius. A mismatch is reduced before it is reported.
///
/// `(cd formal && lake build) && cargo test -p rakkan-detect --test formal_model -- --ignored`
///
/// Properties: R1, R3, R4, R5
#[test]
#[ignore = "needs the Lean reference model: run `lake build` in formal/ first"]
fn packets_and_decoder_match_the_running_model() {
    let decoders = Decoders::new();
    let mut model = Model::start();
    let mut state = 0xf0a1_5eedu32;
    for round in 0..400 {
        let id = xorshift32(&mut state);
        let mut errors = 0u64;
        while errors.count_ones() < round % 8 {
            errors |= 1 << (xorshift32(&mut state) % 64);
        }
        let z: [f64; 64] =
            core::array::from_fn(|_| f64::from(xorshift32(&mut state)) / 2f64.powi(31) - 1.0);
        for (name, code, max) in CODES {
            // The packet, then one read for each radius. The read is made from the model's
            // packet, so that it does not depend on the function under test.
            for t in std::iter::once(None).chain((0..=max).map(Some)) {
                let mut mismatch = |id: u32, errors: u64| -> Option<String> {
                    let mut request = format!("packet {name} {id:08x}");
                    let mut expected = model.answer(&request);
                    if let Some(t) = t {
                        let packet = u64::from_str_radix(&expected, 16).expect("a packet");
                        request = format!("decode {name} {t} {:016x}", packet ^ errors);
                        expected = model.answer(&request);
                    }
                    let got = decoders.answer(&request, &z);
                    (got != expected).then(|| format!("{request}: model {expected}, Rust {got}"))
                };
                if mismatch(id, errors).is_some() {
                    let (id, errors) =
                        minimize((id, errors), |id, errors| mismatch(id, errors).is_some());
                    let what = mismatch(id, errors).expect("still a mismatch");
                    panic!("{code:?}, ID {id:#010x}, wrong bits {errors:#018x}, z {z:?}: {what}");
                }
            }
        }
    }
}
