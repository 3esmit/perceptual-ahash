# ahash

Version 0.1.0

Rust implementation of the 64-bit ImageHash average hash for RGB images.

| Reference | Median time saved | Speedup range | Rust faster | Exact matches |
| --- | ---: | ---: | ---: | ---: |
| ImageHash 4.3.2 | **59.50%** | 2.10×–4.99× | 5/5 | 5/5 |

Each case counts equally in the median. [See per-input timings and resource use](#performance).

## Usage

Add the library to a Rust project with Cargo.

```sh
cargo add --git https://github.com/3esmit/rust-ahash.git --branch main ahash
```

```rust
use ahash::Rgb;

let rgb = vec![127; 64 * 64 * 3];
let image = Rgb { width: 64, height: 64, pixels: &rgb };
let signature = ahash::hash(&image).unwrap();
```

Pass one decoded `Rgb` image with each dimension between 1 and 1024 pixels. Supply exactly `width * height * 3` bytes of packed RGB8 in row-major order, with orientation already applied.

The `Vec<String>` contains one 64-bit hash encoded as 16 hexadecimal digits. Compare the decoded bits by Hamming distance.

Lanczos resampling produces an 8×8 grayscale image. Pixels strictly brighter than the mean set a bit, starting with the most significant bit in each row.

## Release builds

The [release workflow](.github/workflows/release.yml) builds and tests this package with Rust 1.90.0 on Linux and macOS (x86-64 and ARM64) and Windows (x86-64 MSVC). Pull requests and manual runs produce one archive per target in GitHub Actions.

Every target uses the same generated `Cargo.lock` for a given run. Each archive contains the source tree and lockfile in `source/`, the library and its Rust dependencies in `lib/`, and the compiler details in `rustc.txt`. Prebuilt `.rlib` files require the matching target and Rust toolchain. To rebuild from source, run `cargo build --release --locked --all-features` in `source/`.

Pushing a new tag matching the package version (for example, `v1.2.3` for version `1.2.3`) creates a draft GitHub release with all five archives and `SHA256SUMS` after all builds pass. Review the draft before publishing.

## Performance

Times are medians per call. Time saved is the difference between the reference and Rust times divided by the reference time. Speedup is the reference time divided by the Rust time. Values above 1× favor Rust.

### `hash` vs. ImageHash 4.3.2

| Input | Time vs. reference | Speedup | Rust (µs) | Reference (µs) |
| --- | ---: | ---: | ---: | ---: |
| 64×64 noise | **79.98% less** | 4.99× | 12.329 | 61.58 |
| 512×512 noise | **58.18% less** | 2.39× | 852.351 | 2,037.983 |
| 512×512 pattern | **52.32% less** | 2.10× | 751.928 | 1,576.97 |
| 640×480 noise | **59.50% less** | 2.47× | 860.116 | 2,123.984 |
| 1024×1024 noise | **66.61% less** | 2.99× | 3,016.018 | 9,032.447 |

<details>
<summary>hash — latency, throughput, CPU, memory, allocations and I/O</summary>

Each row uses 51 warm Rust calls and 21 reference calls. CPU is mean process time per call. Peak RSS includes the input, libraries and runtime. PSS counts a proportional share of resident pages. VM includes virtual reservations.

| Input | Rust p95 µs | Ref p95 µs | Rust calls/s |
| --- | ---: | ---: | ---: |
| 64×64 noise | 36.79 | 926.0 | 81,110 |
| 512×512 noise | 2540.8 | 3667.2 | 1173.2 |
| 512×512 pattern | 1122.7 | 2699.6 | 1329.9 |
| 640×480 noise | 1320.1 | 3225.9 | 1162.6 |
| 1024×1024 noise | 3833.2 | 16,438 | 331.6 |

| Input | CPU µs | Ref CPU µs | Peak RSS MiB | Ref RSS MiB | End PSS MiB | Peak VM MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 15.36 | 287.3 | 1.99 | 22.91 | 1.27 | 7.20 |
| 512×512 noise | 923.3 | 2293.7 | 2.98 | 24.78 | 2.26 | 8.48 |
| 512×512 pattern | 841.1 | 1800.9 | 2.98 | 24.78 | 2.26 | 8.48 |
| 640×480 noise | 858.6 | 2280.9 | 3.16 | 25.13 | 2.44 | 8.54 |
| 1024×1024 noise | 3022.2 | 10,353 | 6.00 | 30.85 | 5.28 | 12.24 |

Each heap column is in bytes. The allocation counts separate new allocations and reallocations. Growth sums requests plus positive resize increments. Output is live heap held by the returned value.

| Input | Input B | First peak | Warm peak | Alloc / realloc | Growth | Output |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 12,288 | 6,344 | 4,704 | 7 / 0 | 4,752 | 40 |
| 512×512 noise | 786,432 | 276,712 | 266,336 | 7 / 0 | 266,384 | 40 |
| 512×512 pattern | 786,432 | 276,712 | 266,336 | 7 / 0 | 266,384 | 40 |
| 640×480 noise | 921,600 | 336,984 | 311,136 | 7 / 0 | 311,184 | 40 |
| 1024×1024 noise | 3,145,728 | 1,077,224 | 1,056,864 | 7 / 0 | 1,056,912 | 40 |

The first call includes lazy initialization. The last two columns count minor page faults and involuntary context switches across the CPU batch. The rate uses the supplied input bytes.

| Input | First µs | MiB/s | User µs | System µs | CPU use | Batch calls | Faults | Switches |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 41.88 | 950.5 | 15.36 | 0 | 100.01% | 4055 | 0 | 0 |
| 512×512 noise | 2089.5 | 879.9 | 923.3 | 0 | 99.96% | 58 | 0 | 1 |
| 512×512 pattern | 1016.6 | 997.4 | 840.3 | 0.848 | 100.01% | 66 | 0 | 0 |
| 640×480 noise | 1374.7 | 1021.8 | 858.6 | 0 | 100.01% | 58 | 0 | 0 |
| 1024×1024 noise | 4125.3 | 994.7 | 2778.6 | 243.6 | 100.01% | 16 | 0 | 0 |

Initial RSS includes the input. Private memory and the mapped stack are end-of-batch values. Retained bytes count live heap after dropping the first result, including any lazy tables.

| Input | Initial RSS MiB | End RSS MiB | Private MiB | Mapped stack KiB | Retained B |
| --- | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 1.88 | 1.99 | 1.21 | 132 | 1,640 |
| 512×512 noise | 2.62 | 2.98 | 2.21 | 132 | 10,376 |
| 512×512 pattern | 2.62 | 2.98 | 2.21 | 132 | 10,376 |
| 640×480 noise | 2.80 | 3.16 | 2.39 | 132 | 22,528 |
| 1024×1024 noise | 4.93 | 6.00 | 5.22 | 132 | 20,360 |

Disk traffic, block I/O operations and scheduling counters below cover the full CPU batch. Swap is measured at the end.

| Input | Read B | Write B | Blocks in / out | Major faults | Voluntary switches | Swap KiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 512×512 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 512×512 pattern | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 640×480 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 1024×1024 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |

</details>

<details>
<summary>Additional comparison with ImageHash 5.0.3 on the same inputs</summary>

Each row uses 21 warm calls. Match compares the complete output against the selected reference.

| Input | Median µs | p95 µs | CPU µs | Peak RSS MiB | Match |
| --- | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 61.43 | 144.5 | 81.80 | 24.77 | yes |
| 512×512 noise | 1504.7 | 1964.1 | 1560.8 | 26.67 | yes |
| 512×512 pattern | 1397.4 | 1662.3 | 1477.0 | 26.67 | yes |
| 640×480 noise | 1686.6 | 2274.8 | 1765.2 | 27.02 | yes |
| 1024×1024 noise | 5287.9 | 6496.9 | 5460.6 | 32.73 | yes |

</details>

<details>
<summary>Measurement method</summary>

Tests used Rust 1.90.0 in release mode on Linux x86-64 with an Intel Xeon Platinum 8370C. Each process used one logical CPU. Different inputs could run concurrently.

Noise uses NumPy 2.3.5 with a fresh default_rng(51979) for each RGB size. The pattern combines gradients, XOR and products of pixel coordinates. Rust returns hexadecimal strings. The reference timing excludes conversion to hexadecimal.

The Rust timer covers the public call on in-memory input after five warm-ups. It excludes startup, input loading, result checks and destruction. The CPU batch includes result destruction. Calls/s is the reciprocal of the median. The p95 column uses nearest rank.

A separate Rust executable measures live heap bytes above the pre-call baseline. Input, stack space and allocator overhead are excluded. All 11 warm allocation checks agreed. Exact agreement applies to the inputs and reference profiles shown.

</details>

## Implementation notes

Rust sums the 64 thumbnail bytes once and compares `64 × pixel` with that sum. This integer test preserves ImageHash’s strict comparison even when the mean falls between two gray levels. The shared Lanczos filter reuses weights for repeated image dimensions and keeps the grayscale conversion before resizing, since reversing those steps can change the rounded pixels.

### Lossless index storage

An index can store each 16-digit hexadecimal value as 8 bytes, halving the payload. Keep the original byte order and restore leading zeros when formatting the string.

## Development

Run `cargo test --all-features` with Rust 1.90 or later.

## References

- <https://github.com/JohannesBuchner/imagehash>
- <https://github.com/python-pillow/Pillow/blob/13.0.0/src/libImaging/Resample.c>

## Origin and license

This Rust implementation is licensed under [AGPL-3.0-or-later](https://github.com/3esmit/rust-ahash/blob/main/LICENSE).
