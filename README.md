# perceptual-ahash

Rust implementation of the 64-bit ImageHash average hash for RGB images.

## Usage

Add the library to a Rust project with Cargo.

```sh
cargo add --git https://github.com/3esmit/perceptual-ahash.git perceptual-ahash
```

```rust
use perceptual_ahash::Rgb;

let rgb = vec![127; 64 * 64 * 3];
let image = Rgb { width: 64, height: 64, pixels: &rgb };
let signature = perceptual_ahash::hash(&image).unwrap();
```

Pass one decoded `Rgb` image with each dimension between 1 and 1024 pixels. Supply exactly `width * height * 3` bytes of packed RGB8 in row-major order, with orientation already applied.

The `Vec<String>` contains one 64-bit hash encoded as 16 hexadecimal digits. Compare the decoded bits by Hamming distance.

Lanczos resampling produces an 8×8 grayscale image. Pixels strictly brighter than the mean set a bit, starting with the most significant bit in each row.

## Implementation notes

Rust sums the 64 thumbnail bytes once and compares `64 × pixel` with that sum. This integer test preserves ImageHash’s strict comparison even when the mean falls between two gray levels. The shared Lanczos filter reuses weights for repeated image dimensions and keeps the grayscale conversion before resizing, since reversing those steps can change the rounded pixels.

### Lossless index storage

An index can store each 16-digit hexadecimal value as 8 bytes, halving the payload. Keep the original byte order and restore leading zeros when formatting the string. Round-trip checks recovered every tested value. This is an optional storage format. The public API and hashing cost are unchanged.

## Performance and resource use

The v7 run checked all 5 cases below against freshly executed references and the v6 outputs. The v6 column gives the earlier Rust median for the same input. The two runs were independent, so changes between releases also reflect machine load.

Tests used Rust 1.90.0 in release mode on Linux x86-64 with an Intel Xeon Platinum 8370C. Each process ran on one logical CPU. Different cases could run concurrently. Times are per call. Noise uses NumPy 2.3.5 with a fresh default_rng(51979) for each RGB size. The pattern combines gradients, XOR and products of pixel coordinates. Rust returns hexadecimal strings. The reference timing excludes conversion to hexadecimal.

CPU is mean process time per call. Peak RSS includes the input, libraries and runtime. PSS counts a proportional share of resident pages. VM includes virtual reservations. Rust used one thread.

### `hash` and ImageHash 4.3.2

All 5 outputs matched. Rust had a lower median in 5 of 5 cases. Each row uses 51 warm Rust calls and 21 reference calls. A ratio above 1 favors Rust.

| Input | v6 µs | v7 µs | v7 p95 µs | Ref µs | Ref p95 µs | Ref / Rust | Calls/s |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 12.03 | 12.33 | 36.79 | 61.58 | 926.0 | 4.995× | 81,110 |
| 512×512 noise | 653.8 | 852.4 | 2540.8 | 2038.0 | 3667.2 | 2.391× | 1173.2 |
| 512×512 pattern | 652.2 | 751.9 | 1122.7 | 1577.0 | 2699.6 | 2.097× | 1329.9 |
| 640×480 noise | 951.4 | 860.1 | 1320.1 | 2124.0 | 3225.9 | 2.469× | 1162.6 |
| 1024×1024 noise | 2622.7 | 3016.0 | 3833.2 | 9032.4 | 16,438 | 2.995× | 331.6 |

| Input | CPU µs | Ref CPU µs | Peak RSS MiB | Ref RSS MiB | End PSS MiB | Peak VM MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 15.36 | 287.3 | 1.99 | 22.91 | 1.27 | 7.20 |
| 512×512 noise | 923.3 | 2293.7 | 2.98 | 24.78 | 2.26 | 8.48 |
| 512×512 pattern | 841.1 | 1800.9 | 2.98 | 24.78 | 2.26 | 8.48 |
| 640×480 noise | 858.6 | 2280.9 | 3.16 | 25.13 | 2.44 | 8.54 |
| 1024×1024 noise | 3022.2 | 10,353 | 6.00 | 30.85 | 5.28 | 12.24 |

<details>
<summary>Rust allocations, throughput and operating system counters</summary>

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

The Rust timer covers the public call on in-memory input after five warm-ups. It excludes startup, input loading, result checks and destruction. First call reports one cold measurement. A separate CPU batch includes result destruction. Calls/s is the reciprocal of the median. The p95 column uses nearest rank.

A separate Rust executable records live heap bytes above the pre-call baseline. The input, stack space and allocator overhead are excluded. All 11 warm allocation checks agreed. Exact agreement applies to the cases and reference versions shown.

</details>

## Development

Run `cargo test --all-features` with Rust 1.90 or later.

## References

- <https://github.com/JohannesBuchner/imagehash>
- <https://github.com/python-pillow/Pillow/blob/13.0.0/src/libImaging/Resample.c>

## Origin and license

Original Rust implementation at revision `cf2593cf24a7f5633393ce2afda87690086749eb`. See [AGPL-3.0-or-later](https://github.com/3esmit/perceptual-ahash/blob/a829e8be3baad1fdb0c957a532ceac0d262b3d0c/LICENSE).
