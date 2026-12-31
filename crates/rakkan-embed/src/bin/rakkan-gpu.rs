// Runs the embedding shader `shaders/embed.wesl` with wgpu on the Vulkan backend and
// compares every byte of its output with `rakkan_embed::internals::embed_coded` (the CPU reference) on
// the same image, ID, seed, amplitude, chip size, channel and packet code, in five sets
// (and, in a sixth, the values of the generated CRC):
//
// 1. the default packet code, that of the default level `rakkan_format::Level::default()`
//    (level L, the parity code), over the uniform image set;
// 2. the default level itself: the cases of set 1 with the level's amplitude, chip size and
//    channel, against `rakkan_embed::embed`, the CPU default, so the GPU default encodes the
//    same packet as the CPU default;
// 3. the masked embedding, `shaders/embed_masked.wesl` against `rakkan_embed::internals::embed_masked`;
// 4. the plain packet code (code 0, spec sections 3 to 6) over the uniform image
//    set, against `rakkan_embed::embed_with`;
// 5. every amplitude on every byte value: `every_byte_cases`, whose images hold every byte
//    value, with both signs, in each of the four bytes of a word;
// 6. no image: the generated CRC itself, `shaders/crc_values.wesl`, value by value against a
//    CRC written here from its definition (`crc_reference`) and against the generated Rust
//    function, on the inputs of `crc_inputs`, among them the test vectors that Lean printed,
//    whose expected values are compared too. A finite test, not a proof for every input.
//
// For `embed.wesl`, the host computes the two pattern words with
// `rakkan_format::internals::pattern_words`, the same function `embed_coded` calls. So sets 1, 2, 4 and 5
// compare the generated word function `tile_pattern_masked_word` in WESL, with this
// program's packing of the image into words, against the generated pixel function
// `tile_pattern_masked_pixel` in Rust with the loop of `embed_coded`; they do not check the
// packet, the CRC or the parity independently. That is done on the CPU by
// `generated_embedding_equals_the_per_pixel_reference` in `tests/embed.rs`.
//
// Usage: rakkan-gpu [SHADER_DIR]
//
// SHADER_DIR (default: shaders/ of this crate) holds `embed.wesl`, `embed_masked.wesl` and
// `crc_values.wesl`.
// Each is linked with the wesl compiler through `rakkan_kernels::shaders::PACKAGE`, and the
// linked WGSL is passed to wgpu. The image sets are fixed and built here (see `cases`,
// `masked_cases` and `every_byte_cases`).
//
// Prints the adapter, the number of cases and bytes, the number of bytes the CPU changed,
// the number of mismatched bytes, and FNV-1a 64 hashes of all inputs and outputs, for each
// of the five image comparisons, and the number of inputs and of mismatched values of the CRC.
// Exit code 0 if every byte and value matched, 1 if one did not, 2 on a usage or setup error.
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};
use std::process::exit;

use rakkan_embed::embed;
use rakkan_embed::internals::{embed_coded, embed_masked, Masking};
use rakkan_format::internals::{channel_mask, pattern_words, MAGIC};
use rakkan_format::{Channel, Code, Key, Level, Pattern};
use rakkan_kernels::checksum::crc16_ccitt_false::crc16_ccitt_false_magic_id;
use rakkan_kernels::random::xorshift32::xorshift32_step;
use wgpu::util::DeviceExt;

const WORKGROUP: u32 = 64;
const MAX_GROUPS_X: u32 = 1024;

fn fail(msg: String) -> ! {
    eprintln!("{msg}");
    exit(2);
}

/// One embedding: the image and every parameter of `embed_with`.
struct Case {
    seed: u32,
    id: u32,
    /// The amplitude, or the gain in sixteenths of a level when `masking` is set.
    amplitude: u8,
    masking: Option<Masking>,
    /// The packet code; the masked shader supports only [`Code::Plain`].
    code: Code,
    /// The CPU reference is `rakkan_embed::embed`, the default level, instead of
    /// `embed_coded` with the parameters above (which must then be the default level's).
    default_api: bool,
    chip: usize,
    channel: Channel,
    width: usize,
    height: usize,
    channels: usize,
    content: &'static str,
    pixels: Vec<u8>,
}

/// `n` bytes of the given content kind, from xorshift32 started at `state` (nonzero).
fn content(kind: &str, n: usize, state: u32) -> Vec<u8> {
    let mut x = state;
    let mut next = || {
        x = xorshift32_step(x);
        (x >> 24) as u8
    };
    match kind {
        "random" => (0..n).map(|_| next()).collect(),
        "zero" => vec![0; n],
        "full" => vec![255; n],
        // Noise around 128 whose spread changes every 97 bytes, from ±128 down to ±1, so
        // that the window variance of the masked embedding varies across the image.
        "patches" => (0..n)
            .map(|i| (128 + ((next() as i32 - 128) >> ((i / 97) % 8))) as u8)
            .collect(),
        // Values within 4 of 0 or 255, where the clamp acts.
        "edges" => (0..n)
            .map(|_| {
                let v = next();
                if v & 0x80 == 0 {
                    v & 3
                } else {
                    252 | (v & 3)
                }
            })
            .collect(),
        _ => unreachable!(),
    }
}

/// The image set. Small images: every combination of 6 sizes, 4 content kinds, 3 or 4
/// bytes per pixel, chip sizes 1, 2, 3, 4, 8, both channels and amplitudes 0, 1, 2, 4,
/// 255. Large images: 512 × 512 random content, every combination of the chip sizes,
/// channels, bytes per pixel and amplitudes 1, 2, 4. Case `i` takes seed `SEEDS[i % 8]`
/// and ID `IDS[(i / 8) % 8]`, so every seed meets every ID.
fn cases() -> Vec<Case> {
    const SEEDS: [u32; 8] = [
        0xd597_6a94,
        1,
        0xffff_ffff,
        0x8000_0000,
        0xb663_51fb,
        0x1234_5678,
        0xdead_beef,
        42,
    ];
    const IDS: [u32; 8] = [
        0,
        1,
        0x1234_5678,
        0xffff_ffff,
        0x8000_0000,
        0x0000_ffff,
        0xcafe_f00d,
        0x2026_1130,
    ];
    let small = [(1, 1), (7, 5), (8, 8), (13, 17), (64, 64), (257, 129)];
    let chips = [1, 2, 3, 4, 8];
    let channels_kinds = [Channel::Blue, Channel::Luma];
    let mut params = Vec::new();
    for &(w, h) in &small {
        for kind in ["random", "zero", "full", "edges"] {
            for bpp in [3, 4] {
                for &chip in &chips {
                    for &ch in &channels_kinds {
                        for a in [0u8, 1, 2, 4, 255] {
                            params.push((w, h, kind, bpp, chip, ch, a));
                        }
                    }
                }
            }
        }
    }
    for bpp in [3, 4] {
        for &chip in &chips {
            for &ch in &channels_kinds {
                for a in [1u8, 2, 4] {
                    params.push((512, 512, "random", bpp, chip, ch, a));
                }
            }
        }
    }
    params
        .into_iter()
        .enumerate()
        .map(
            |(i, (width, height, kind, channels, chip, channel, amplitude))| Case {
                seed: SEEDS[i % 8],
                id: IDS[(i / 8) % 8],
                amplitude,
                masking: None,
                code: Level::default().code(),
                default_api: false,
                chip,
                channel,
                width,
                height,
                channels,
                content: kind,
                pixels: content(
                    kind,
                    width * height * channels,
                    0x0005_eed5 ^ (i as u32 + 1),
                ),
            },
        )
        .collect()
}

/// The image set of the masked shader. Small images: every combination of 5 sizes, 5
/// content kinds, 3 or 4 bytes per pixel, chip sizes 1, 3 and 8, both channels and 8
/// settings of (gain, knee, largest amplitude). Large images: 512 × 512 `patches`, every
/// combination of 3 or 4 bytes per pixel, chip sizes 1 and 4, both channels and gains 16,
/// 24 and 40 with knee 29 and largest amplitude 8. Seeds and IDs as in `cases`.
fn masked_cases() -> Vec<Case> {
    const SEEDS: [u32; 8] = [
        0xd597_6a94,
        1,
        0xffff_ffff,
        0x8000_0000,
        0xb663_51fb,
        0x1234_5678,
        0xdead_beef,
        42,
    ];
    const IDS: [u32; 8] = [
        0,
        1,
        0x1234_5678,
        0xffff_ffff,
        0x8000_0000,
        0x0000_ffff,
        0xcafe_f00d,
        0x2026_1130,
    ];
    let small = [(1, 1), (7, 5), (13, 17), (64, 64), (257, 129)];
    let settings: [(u8, u32, u8); 8] = [
        (0, 29, 8),
        (12, 29, 8),
        (16, 29, 8),
        (40, 29, 8),
        (255, 29, 8),
        (16, 1, 255),
        (255, 255, 255),
        (200, 7, 0),
    ];
    let mut params = Vec::new();
    for &(w, h) in &small {
        for kind in ["random", "zero", "full", "edges", "patches"] {
            for bpp in [3, 4] {
                for chip in [1, 3, 8] {
                    for ch in [Channel::Blue, Channel::Luma] {
                        for &s in &settings {
                            params.push((w, h, kind, bpp, chip, ch, s));
                        }
                    }
                }
            }
        }
    }
    for bpp in [3, 4] {
        for chip in [1, 4] {
            for ch in [Channel::Blue, Channel::Luma] {
                for gain in [16u8, 24, 40] {
                    params.push((512, 512, "patches", bpp, chip, ch, (gain, 29, 8)));
                }
            }
        }
    }
    params
        .into_iter()
        .enumerate()
        .map(
            |(i, (width, height, kind, channels, chip, channel, (gain, knee, max)))| Case {
                seed: SEEDS[i % 8],
                id: IDS[(i / 8) % 8],
                amplitude: gain,
                masking: Some(Masking { knee, max }),
                code: Code::Plain,
                default_api: false,
                chip,
                channel,
                width,
                height,
                channels,
                content: kind,
                pixels: content(
                    kind,
                    width * height * channels,
                    0x00ba_5eed ^ (i as u32 + 1),
                ),
            },
        )
        .collect()
}

/// For each amplitude from 0 to 255, one 128 × 128 image in which every pixel of the 8 × 8
/// tile `v` has the value `v`. With 3 bytes per pixel that all move and a chip size of 1,
/// each value is moved up and down in each of the four bytes of a word, which is checked.
fn every_byte_cases() -> Vec<Case> {
    const SIZE: usize = 128;
    let (seed, id, code) = (0xd597_6a94, 42, Level::default().code());
    let value = |pixel: usize| (pixel / SIZE / 8 * (SIZE / 8) + pixel % SIZE / 8) as u8;
    let key = Key::from_seed(NonZeroU32::new(seed).expect("the seed is nonzero"));
    let (g0, g1) = pattern_words(&key, id, code);
    let pattern = (g0 as u64) << 32 | g1 as u64;
    let mut seen = [false; 256 * 2 * 4];
    for b in 0..SIZE * SIZE * 3 {
        let pixel = b / 3;
        let k = pixel % SIZE % 8 + 8 * (pixel / SIZE % 8);
        let up = pattern >> (63 - k) & 1;
        seen[(value(pixel) as usize * 2 + up as usize) * 4 + b % 4] = true;
    }
    assert!(seen.iter().all(|&s| s), "a value, sign or byte is missing");
    (0..=255)
        .map(|amplitude| Case {
            seed,
            id,
            amplitude,
            masking: None,
            code,
            default_api: false,
            chip: 1,
            channel: Channel::Luma,
            width: SIZE,
            height: SIZE,
            channels: 3,
            content: "every value",
            pixels: (0..SIZE * SIZE).flat_map(|p| [value(p); 3]).collect(),
        })
        .collect()
}

fn fnv1a(h: &mut u64, bytes: &[u8]) {
    for &b in bytes {
        *h = (*h ^ b as u64).wrapping_mul(0x0000_0100_0000_01b3);
    }
}

/// Runs the linked WGSL on one case and returns the embedded image.
fn run_gpu(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    pipeline: &wgpu::ComputePipeline,
    case: &Case,
) -> Vec<u8> {
    let len = case.pixels.len();
    assert!(len < 1 << 31, "the image is too large for u32 indices");
    let mut padded = case.pixels.clone();
    padded.resize(len.div_ceil(4) * 4, 0);
    let words = match case.masking {
        // embed_masked.wesl: seed, id, amplitude (the gain), chip, luma, width, height,
        // channels, knee, largest amplitude, and two words of padding to a multiple of 16
        // bytes.
        Some(m) => vec![
            case.seed,
            case.id,
            case.amplitude as u32,
            case.chip as u32,
            u32::from(case.channel == Channel::Luma),
            case.width as u32,
            case.height as u32,
            case.channels as u32,
            m.knee,
            m.max as u32,
            0,
            0,
        ],
        // embed.wesl: the two pattern words of rakkan_format::internals::pattern_words (computed once
        // per image on the host, as embed_coded does), amplitude, chip, the channel mask,
        // width, channels, and one word of padding to a multiple of 16 bytes.
        None => {
            let key = Key::from_seed(NonZeroU32::new(case.seed).expect("seeds are nonzero"));
            let (g0, g1) = pattern_words(&key, case.id, case.code);
            vec![
                g0,
                g1,
                case.amplitude as u32,
                case.chip as u32,
                channel_mask(case.channel),
                case.width as u32,
                case.channels as u32,
                0,
            ]
        }
    };
    let params: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    let params_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: None,
        contents: &params,
        usage: wgpu::BufferUsages::UNIFORM,
    });
    let image_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: None,
        contents: &padded,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
    });
    // The masked shader reads the original from a separate buffer; its output buffer starts
    // as a copy too, but every word of it is overwritten.
    let source_buf = case.masking.map(|_| {
        device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: None,
            contents: &padded,
            usage: wgpu::BufferUsages::STORAGE,
        })
    });
    let buffers: Vec<&wgpu::Buffer> = match &source_buf {
        None => vec![&params_buf, &image_buf],
        Some(source) => vec![&params_buf, source, &image_buf],
    };
    let mut out = dispatch(
        device,
        queue,
        pipeline,
        &buffers,
        &image_buf,
        (padded.len() / 4) as u32,
    );
    out.truncate(len);
    out
}

/// Runs `pipeline` with `buffers` at the bindings 0, 1, ... of group 0 and enough workgroups
/// for `items` invocations, and returns the bytes of `output`.
fn dispatch(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    pipeline: &wgpu::ComputePipeline,
    buffers: &[&wgpu::Buffer],
    output: &wgpu::Buffer,
    items: u32,
) -> Vec<u8> {
    let size = output.size();
    let read_buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let entries: Vec<wgpu::BindGroupEntry> = buffers
        .iter()
        .zip(0..)
        .map(|(buffer, binding)| wgpu::BindGroupEntry {
            binding,
            resource: buffer.as_entire_binding(),
        })
        .collect();
    let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &pipeline.get_bind_group_layout(0),
        entries: &entries,
    });
    let groups = items.div_ceil(WORKGROUP);
    let (gx, gy) = if groups <= MAX_GROUPS_X {
        (groups, 1)
    } else {
        (MAX_GROUPS_X, groups.div_ceil(MAX_GROUPS_X))
    };
    let mut encoder = device.create_command_encoder(&Default::default());
    {
        let mut pass = encoder.begin_compute_pass(&Default::default());
        pass.set_pipeline(pipeline);
        pass.set_bind_group(0, &bind, &[]);
        pass.dispatch_workgroups(gx, gy, 1);
    }
    encoder.copy_buffer_to_buffer(output, 0, &read_buf, 0, size);
    queue.submit([encoder.finish()]);
    let slice = read_buf.slice(..);
    slice.map_async(wgpu::MapMode::Read, |r| {
        r.expect("mapping the output buffer failed")
    });
    device
        .poll(wgpu::PollType::Wait {
            submission_index: None,
            timeout: None,
        })
        .unwrap_or_else(|e| fail(format!("waiting for the GPU failed: {e}")));
    let out = slice
        .get_mapped_range()
        .unwrap_or_else(|e| fail(format!("cannot read the output buffer: {e}")))
        .to_vec();
    read_buf.unmap();
    out
}

/// Links `SHADER_DIR/name` with the WESL package of Evident and builds its pipeline.
fn pipeline(device: &wgpu::Device, shaders: &Path, name: &str) -> wgpu::ComputePipeline {
    let entry = shaders.join(name);
    let options = wesl::CompileOptions {
        dependencies: vec![&rakkan_kernels::shaders::PACKAGE],
        ..Default::default()
    };
    let wgsl = wesl::Compiler::new(options)
        .compile(&entry)
        .unwrap_or_else(|e| fail(format!("{}: wesl failed to link:\n{e}", entry.display())))
        .to_string();
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: None,
        source: wgpu::ShaderSource::Wgsl(wgsl.into()),
    });
    device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: None,
        layout: None,
        module: &module,
        entry_point: Some("main"),
        compilation_options: Default::default(),
        cache: None,
    })
}

/// Runs every case on the GPU and on the CPU, prints the counts and hashes, and returns the
/// number of mismatched bytes.
fn compare(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    pipeline: &wgpu::ComputePipeline,
    cases: &[Case],
) -> usize {
    let (mut bytes, mut changed, mut mismatched, mut failed_cases) =
        (0usize, 0usize, 0usize, 0usize);
    let (mut h_in, mut h_cpu, mut h_gpu) = (
        0xcbf2_9ce4_8422_2325u64,
        0xcbf2_9ce4_8422_2325u64,
        0xcbf2_9ce4_8422_2325u64,
    );
    for (i, case) in cases.iter().enumerate() {
        let key = Key::from_seed(NonZeroU32::new(case.seed).expect("seeds are nonzero"));
        let mut cpu = case.pixels.clone();
        let pattern = Pattern {
            chip: case.chip,
            channel: case.channel,
        };
        match case.masking {
            None if case.default_api => {
                let l = Level::default();
                assert_eq!(
                    (case.amplitude, pattern, case.code),
                    (l.amplitude(), l.pattern(), l.code()),
                    "case {i}"
                );
                embed(
                    &key,
                    case.id,
                    &mut cpu,
                    case.width,
                    case.height,
                    case.channels,
                )
            }
            None => embed_coded(
                &key,
                case.id,
                case.code,
                case.amplitude,
                pattern,
                &mut cpu,
                case.width,
                case.height,
                case.channels,
            ),
            Some(m) => embed_masked(
                &key,
                case.id,
                case.amplitude,
                m,
                pattern,
                &mut cpu,
                case.width,
                case.height,
                case.channels,
            ),
        }
        let gpu = run_gpu(device, queue, pipeline, case);
        fnv1a(&mut h_in, &case.pixels);
        fnv1a(&mut h_cpu, &cpu);
        fnv1a(&mut h_gpu, &gpu);
        bytes += cpu.len();
        changed += cpu.iter().zip(&case.pixels).filter(|(a, b)| a != b).count();
        let bad: Vec<usize> = (0..cpu.len()).filter(|&j| cpu[j] != gpu[j]).collect();
        if !bad.is_empty() {
            failed_cases += 1;
            mismatched += bad.len();
            if failed_cases <= 5 {
                let masking = case
                    .masking
                    .map_or(String::new(), |m| format!(" knee {} max {}", m.knee, m.max));
                println!(
                    "  case {i}: {}x{}x{} {} seed {:#010x} id {:#010x} A {}{masking} c {} {}: {} mismatched bytes, first at byte {}: input {}, cpu {}, gpu {}",
                    case.width,
                    case.height,
                    case.channels,
                    case.content,
                    case.seed,
                    case.id,
                    case.amplitude,
                    case.chip,
                    case.channel.name(),
                    bad.len(),
                    bad[0],
                    case.pixels[bad[0]],
                    cpu[bad[0]],
                    gpu[bad[0]]
                );
            }
        }
    }
    println!(
        "{} cases, {bytes} bytes, {changed} bytes changed by the CPU embedding, {failed_cases} cases and {mismatched} bytes mismatched",
        cases.len()
    );
    println!("input fnv1a64 {h_in:016x}, cpu output fnv1a64 {h_cpu:016x}, gpu output fnv1a64 {h_gpu:016x}");
    mismatched
}

/// CRC-16/CCITT-FALSE from its definition (polynomial 0x1021, initial value 0xFFFF, no
/// reflection, no final xor), bit by bit: the reference of the CRC comparison. It shares no
/// code with the generated functions.
fn crc_reference(data: &[u8]) -> u16 {
    data.iter().fold(0xFFFF, |crc, &byte| {
        (0..8).fold(crc ^ (byte as u16) << 8, |c, _| {
            if c & 0x8000 != 0 {
                c << 1 ^ 0x1021
            } else {
                c << 1
            }
        })
    })
}

/// The test vectors of the generated CRC: lines `magic id crc` (decimal), computed by
/// compiled Lean from the mathematical definition (see `test-vectors/README.md`).
const CRC_VECTORS: &str = include_str!("../../../../test-vectors/crc16_ccitt_false.txt");

/// [`crc_reference`] of the six bytes that the generated functions hash: the low 16 bits of
/// `magic`, then `id`, both big-endian.
fn crc_reference_magic_id(magic: u32, id: u32) -> u32 {
    let mut data = [0; 6];
    data[..2].copy_from_slice(&(magic as u16).to_be_bytes());
    data[2..].copy_from_slice(&id.to_be_bytes());
    crc_reference(&data) as u32
}

/// The inputs `(magic, id)` of the CRC comparison: the inputs of [`CRC_VECTORS`], every
/// 16-bit magic with six IDs at the ends and the middle of the range, every ID with one bit
/// set or one bit clear with the magics 0, [`MAGIC`] and 0xFFFF, and 2^20 pseudorandom pairs
/// (SplitMix64, fixed seed), half of them with [`MAGIC`], the only magic of the format.
fn crc_inputs() -> Vec<(u32, u32)> {
    let mut inputs = Vec::new();
    for line in CRC_VECTORS.lines().filter(|l| !l.starts_with('#')) {
        let row: Vec<u32> = line
            .split(' ')
            .map(|n| {
                n.parse()
                    .expect("crc16_ccitt_false.txt holds decimal numbers")
            })
            .collect();
        let [magic, id, crc] = row[..] else {
            panic!("crc16_ccitt_false.txt: {line:?}")
        };
        assert_eq!(
            crc_reference_magic_id(magic, id),
            crc,
            "crc16_ccitt_false.txt: {line:?}"
        );
        inputs.push((magic, id));
    }
    assert!(!inputs.is_empty(), "crc16_ccitt_false.txt has no rows");
    println!("{} Lean test vectors equal the reference", inputs.len());
    for magic in 0..=0xFFFF {
        for id in [0, 1, 0x7FFF_FFFF, 0x8000_0000, 0xFFFF_FFFE, 0xFFFF_FFFF] {
            inputs.push((magic, id));
        }
    }
    for magic in [0, MAGIC as u32, 0xFFFF] {
        for i in 0..32 {
            inputs.push((magic, 1 << i));
            inputs.push((magic, !(1 << i)));
        }
    }
    let mut state = 0x5eed_0c2cu64;
    for i in 0..1 << 20 {
        state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        let magic = if i % 2 == 0 {
            MAGIC as u32
        } else {
            (z >> 48) as u32
        };
        inputs.push((magic, z as u32));
    }
    inputs
}

/// Runs the generated WESL CRC on [`crc_inputs`], prints the counts, and returns the number
/// of inputs on which it or the generated Rust CRC is not [`crc_reference`]. The whole `u32`
/// is compared, so the high 16 bits must be zero.
fn compare_crc(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    pipeline: &wgpu::ComputePipeline,
) -> usize {
    // The published check value of CRC-16/CCITT-FALSE.
    assert_eq!(crc_reference(b"123456789"), 0x29B1);
    let inputs = crc_inputs();
    // The third word starts as a value that no CRC has, so a row the shader skips is found.
    let rows: Vec<u8> = inputs
        .iter()
        .flat_map(|&(magic, id)| [magic, id, u32::MAX, 0])
        .flat_map(u32::to_le_bytes)
        .collect();
    let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: None,
        contents: &rows,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
    });
    let out = dispatch(
        device,
        queue,
        pipeline,
        &[&buffer],
        &buffer,
        inputs.len() as u32,
    );
    let mut mismatched = 0;
    for (&(magic, id), row) in inputs.iter().zip(out.as_chunks::<16>().0) {
        let gpu = u32::from_le_bytes([row[8], row[9], row[10], row[11]]);
        let cpu = crc16_ccitt_false_magic_id(magic, id);
        let expected = crc_reference_magic_id(magic, id);
        if gpu != expected || cpu != expected {
            mismatched += 1;
            if mismatched <= 5 {
                println!("  magic {magic:#06x} id {id:#010x}: expected {expected:#06x}, cpu {cpu:#x}, gpu {gpu:#x}");
            }
        }
    }
    println!(
        "{} inputs, {mismatched} CRC values mismatched",
        inputs.len()
    );
    mismatched
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() > 2 {
        fail("usage: rakkan-gpu [SHADER_DIR]".to_string());
    }
    let shaders = match args.get(1) {
        None => Path::new(env!("CARGO_MANIFEST_DIR")).join("shaders"),
        Some(d) => PathBuf::from(d),
    };

    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends: wgpu::Backends::VULKAN,
        ..wgpu::InstanceDescriptor::new_without_display_handle()
    });
    let adapter = pollster::block_on(instance.request_adapter(&Default::default()))
        .unwrap_or_else(|e| fail(format!("no Vulkan adapter: {e}")));
    let info = adapter.get_info();
    println!(
        "adapter: name {:?}, device type {:?}, driver {:?}, driver info {:?}, backend {:?}, vendor {:#x}, device {:#x}",
        info.name, info.device_type, info.driver, info.driver_info, info.backend, info.vendor, info.device
    );
    let (device, queue) = pollster::block_on(adapter.request_device(&Default::default()))
        .unwrap_or_else(|e| fail(format!("cannot create the device: {e}")));

    let level = Level::default();
    let uniform = pipeline(&device, &shaders, "embed.wesl");
    println!(
        "default packet code (embed.wesl, code {} of level {}, the uniform image set):",
        level.code().name(),
        level.name()
    );
    let default_code = compare(&device, &queue, &uniform, &cases());
    if default_code > 0 {
        println!("FAILED: some GPU output bytes differ from rakkan_embed::internals::embed_coded with the default code");
    } else {
        println!(
            "all GPU output bytes equal rakkan_embed::internals::embed_coded with the default code"
        );
    }
    let p = level.pattern();
    println!(
        "default level {} (embed.wesl, A = {}, chip size {}, channel {}, code {}), against rakkan_embed::embed:",
        level.name(),
        level.amplitude(),
        p.chip,
        p.channel.name(),
        level.code().name()
    );
    let default_cases: Vec<Case> = cases()
        .into_iter()
        .filter(|c| c.amplitude == level.amplitude() && c.chip == p.chip && c.channel == p.channel)
        .map(|c| Case {
            default_api: true,
            ..c
        })
        .collect();
    let default_level = compare(&device, &queue, &uniform, &default_cases);
    if default_level > 0 || default_cases.is_empty() {
        println!(
            "FAILED: some GPU output bytes differ from rakkan_embed::embed, or there were no cases"
        );
    } else {
        println!("all GPU output bytes equal rakkan_embed::embed, the CPU default");
    }
    println!("masked embedding (embed_masked.wesl):");
    let masked = compare(
        &device,
        &queue,
        &pipeline(&device, &shaders, "embed_masked.wesl"),
        &masked_cases(),
    );
    if masked > 0 {
        println!("FAILED: some GPU output bytes differ from rakkan_embed::internals::embed_masked");
    } else {
        println!("all GPU output bytes equal rakkan_embed::internals::embed_masked");
    }
    println!("plain packet code (embed.wesl, code 0, the uniform image set):");
    let plain_cases: Vec<Case> = cases()
        .into_iter()
        .map(|c| Case {
            code: Code::Plain,
            ..c
        })
        .collect();
    let plain = compare(&device, &queue, &uniform, &plain_cases);
    if plain > 0 {
        println!(
            "FAILED: some GPU output bytes differ from rakkan_embed::embed_with (the plain packet)"
        );
    } else {
        println!("all GPU output bytes equal rakkan_embed::embed_with (the plain packet)");
    }
    println!("every amplitude on every byte value (embed.wesl, the default packet code):");
    let every_byte = compare(&device, &queue, &uniform, &every_byte_cases());
    if every_byte > 0 {
        println!("FAILED: some GPU output bytes differ from rakkan_embed::internals::embed_coded at some amplitude");
    } else {
        println!(
            "all GPU output bytes equal rakkan_embed::internals::embed_coded at every amplitude"
        );
    }
    println!("CRC values (crc_values.wesl), against a reference written from the definition:");
    let crc = compare_crc(
        &device,
        &queue,
        &pipeline(&device, &shaders, "crc_values.wesl"),
    );
    if crc > 0 {
        println!("FAILED: some CRC values of the GPU or the CPU differ from the reference");
    } else {
        println!("all CRC values of the GPU and the CPU equal the reference");
    }
    if default_code > 0
        || default_level > 0
        || default_cases.is_empty()
        || masked > 0
        || plain > 0
        || every_byte > 0
        || crc > 0
    {
        exit(1);
    }
}
