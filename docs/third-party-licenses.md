# Third-party licenses

rulogman itself is distributed under the [MIT license](../LICENSE). It is built
from the open source work listed here, each part under its own license. A
license named below is the one the project declares; the full text, with its
copyright notice, is in the project's repository at the link.

## Color themes

The built-in UI themes and terminal color schemes adapt published color
schemes: One Dark and One Light, Solarized, Gruvbox, Dracula and Catppuccin.
Each of them is released under the MIT license. Their authors, and where each
one comes from, are listed under
[Color themes](../README.md#color-themes) in the README.

## Rust crates

Every crate the rulogman executable links, on any of the six platforms a
release is built for. Crates used only to build or to test it are not included.
Four of the [gpui](https://github.com/zed-industries/gpui) crates are vendored
and patched in [rugpui](https://github.com/xcomart/rugpui); they keep their
upstream licenses.

The table is generated from `Cargo.lock`. After a dependency changes, run:

```sh
python3 scripts/third-party-licenses.py
```

<!-- third-party-crates:start -->
769 crates, by license:

| License | Crates |
| --- | ---: |
| Apache-2.0 OR MIT | 479 |
| MIT | 156 |
| Apache-2.0 | 31 |
| Apache-2.0 OR MIT OR Zlib | 26 |
| Unicode-3.0 | 22 |
| MIT OR Unlicense | 15 |
| BSD-3-Clause | 10 |
| BSD-2-Clause | 4 |
| Apache-2.0 OR Apache-2.0 WITH LLVM-exception OR MIT | 3 |
| Apache-2.0 OR BSD-2-Clause OR MIT | 3 |
| ISC | 3 |
| Apache-2.0 OR BSD-3-Clause | 2 |
| Zlib | 2 |
| (Apache-2.0 OR MIT) AND BSD-3-Clause | 1 |
| (MIT OR Apache-2.0) AND Unicode-3.0 | 1 |
| 0BSD OR Apache-2.0 OR MIT | 1 |
| Apache-2.0 AND ISC | 1 |
| Apache-2.0 OR BSD-2-Clause | 1 |
| Apache-2.0 OR BSL-1.0 | 1 |
| Apache-2.0 OR CC0-1.0 | 1 |
| Apache-2.0 OR CC0-1.0 OR MIT-0 | 1 |
| Apache-2.0 OR GPL-2.0-only | 1 |
| Apache-2.0 OR ISC OR MIT | 1 |
| CC0-1.0 | 1 |
| CDLA-Permissive-2.0 | 1 |
| MPL-2.0 | 1 |

| Crate | Version | License | Platforms |
| --- | --- | --- | --- |
| [accesskit](https://github.com/AccessKit/accesskit) | 0.24.1 | Apache-2.0 OR MIT | all |
| [accesskit_atspi_common](https://github.com/AccessKit/accesskit) | 0.19.1 | Apache-2.0 OR MIT | Linux |
| [accesskit_consumer](https://github.com/AccessKit/accesskit) | 0.38.0 | Apache-2.0 OR MIT | all |
| [accesskit_macos](https://github.com/AccessKit/accesskit) | 0.26.3 | Apache-2.0 OR MIT | macOS |
| [accesskit_unix](https://github.com/AccessKit/accesskit) | 0.22.1 | Apache-2.0 OR MIT | Linux |
| [accesskit_windows](https://github.com/AccessKit/accesskit) | 0.34.0 | Apache-2.0 OR MIT | Windows |
| [addr2line](https://github.com/gimli-rs/addr2line) | 0.25.1 | Apache-2.0 OR MIT | Linux, macOS |
| [adler2](https://github.com/oyvindln/adler2) | 2.0.1 | 0BSD OR Apache-2.0 OR MIT | all |
| [aead](https://github.com/RustCrypto/traits) | 0.6.1 | Apache-2.0 OR MIT | all |
| [aes](https://github.com/RustCrypto/block-ciphers) | 0.8.4 | Apache-2.0 OR MIT | Linux |
| [aes](https://github.com/RustCrypto/block-ciphers) | 0.9.1 | Apache-2.0 OR MIT | all |
| [aes-gcm](https://github.com/RustCrypto/AEADs) | 0.11.0 | Apache-2.0 OR MIT | all |
| [ahash](https://github.com/tkaitchuck/ahash) | 0.8.12 | Apache-2.0 OR MIT | all |
| [aho-corasick](https://github.com/BurntSushi/aho-corasick) | 1.1.4 | MIT OR Unlicense | all |
| [alacritty_terminal](https://github.com/alacritty/alacritty) | 0.26.0 | Apache-2.0 | all |
| [aligned](https://github.com/rust-embedded-community/aligned) | 0.4.3 | Apache-2.0 OR MIT | all |
| [aligned-vec](https://github.com/sarah-ek/aligned-vec/) | 0.6.4 | MIT | all |
| [alloca](https://github.com/playXE/alloca-rs) | 0.4.0 | MIT | all |
| [allocator-api2](https://github.com/zakarumych/allocator-api2) | 0.2.21 | Apache-2.0 OR MIT | all |
| [anes](https://github.com/zrzka/anes-rs) | 0.1.6 | Apache-2.0 OR MIT | all |
| [annotate-snippets](https://github.com/rust-lang/annotate-snippets-rs) | 0.12.16 | Apache-2.0 OR MIT | all |
| [anstream](https://github.com/rust-cli/anstyle.git) | 1.0.0 | Apache-2.0 OR MIT | all |
| [anstyle](https://github.com/rust-cli/anstyle.git) | 1.0.14 | Apache-2.0 OR MIT | all |
| [anstyle-parse](https://github.com/rust-cli/anstyle.git) | 1.0.0 | Apache-2.0 OR MIT | all |
| [anstyle-query](https://github.com/rust-cli/anstyle.git) | 1.1.5 | Apache-2.0 OR MIT | all |
| [anstyle-wincon](https://github.com/rust-cli/anstyle.git) | 3.0.11 | Apache-2.0 OR MIT | Windows |
| [anyhow](https://github.com/dtolnay/anyhow) | 1.0.104 | Apache-2.0 OR MIT | all |
| [apple-native-keyring-store](https://github.com/open-source-cooperative/apple-native-keyring-store.git) | 1.0.1 | Apache-2.0 OR MIT | macOS |
| [arc-swap](https://github.com/vorner/arc-swap) | 1.9.2 | Apache-2.0 OR MIT | all |
| [arg_enum_proc_macro](https://github.com/lu-zero/arg_enum_proc_macro) | 0.3.4 | MIT | all |
| [argon2](https://github.com/RustCrypto/password-hashes) | 0.6.0-rc.8 | Apache-2.0 OR MIT | all |
| [arraydeque](https://github.com/andylokandy/arraydeque) | 0.5.1 | Apache-2.0 OR MIT | all |
| [arrayref](https://github.com/droundy/arrayref) | 0.3.9 | BSD-2-Clause | all |
| [arrayvec](https://github.com/bluss/arrayvec) | 0.7.8 | Apache-2.0 OR MIT | all |
| [as-raw-xcb-connection](https://github.com/psychon/as-raw-xcb-connection) | 1.0.1 | Apache-2.0 OR MIT | Linux |
| [as-slice](https://github.com/japaric/as-slice) | 0.2.1 | Apache-2.0 OR MIT | all |
| [ash](https://github.com/ash-rs/ash) | 0.38.0+1.3.281 | Apache-2.0 OR MIT | Linux |
| [ashpd](https://github.com/bilelmoussaoui/ashpd) | 0.13.13 | MIT | Linux |
| [ashpd](https://github.com/bilelmoussaoui/ashpd) | 0.14.3 | MIT | Linux |
| [async-broadcast](https://github.com/smol-rs/async-broadcast) | 0.7.2 | Apache-2.0 OR MIT | Linux |
| [async-channel](https://github.com/smol-rs/async-channel) | 2.5.0 | Apache-2.0 OR MIT | all |
| [async-executor](https://github.com/smol-rs/async-executor) | 1.14.1 | Apache-2.0 OR MIT | Linux |
| [async-fs](https://github.com/smol-rs/async-fs) | 2.2.0 | Apache-2.0 OR MIT | Linux |
| [async-io](https://github.com/smol-rs/async-io) | 2.6.0 | Apache-2.0 OR MIT | Linux |
| [async-lock](https://github.com/smol-rs/async-lock) | 3.4.2 | Apache-2.0 OR MIT | Linux |
| [async-net](https://github.com/smol-rs/async-net) | 2.0.0 | Apache-2.0 OR MIT | Linux |
| [async-process](https://github.com/smol-rs/async-process) | 2.5.0 | Apache-2.0 OR MIT | Linux |
| [async-recursion](https://github.com/dcchut/async-recursion) | 1.1.1 | Apache-2.0 OR MIT | Linux |
| [async-signal](https://github.com/smol-rs/async-signal) | 0.2.14 | Apache-2.0 OR MIT | Linux |
| [async-task](https://github.com/smol-rs/async-task) | 4.8.0 | Apache-2.0 OR MIT | all |
| [async-trait](https://github.com/dtolnay/async-trait) | 0.1.92 | Apache-2.0 OR MIT | all |
| [atomic](https://github.com/Amanieu/atomic-rs) | 0.5.3 | Apache-2.0 OR MIT | all |
| [atomic-waker](https://github.com/smol-rs/atomic-waker) | 1.1.2 | Apache-2.0 OR MIT | Linux, Windows |
| [atspi](https://github.com/odilia-app/atspi) | 0.29.0 | Apache-2.0 OR MIT | Linux |
| [atspi-common](https://github.com/odilia-app/atspi) | 0.13.0 | Apache-2.0 OR MIT | Linux |
| [atspi-proxies](https://github.com/odilia-app/atspi) | 0.13.0 | Apache-2.0 OR MIT | Linux |
| [av-scenechange](https://github.com/rust-av/av-scenechange) | 0.14.1 | MIT | all |
| [av1-grain](https://github.com/rust-av/av1-grain) | 0.2.5 | BSD-2-Clause | all |
| [avif-serialize](https://github.com/kornelski/avif-serialize) | 0.8.9 | BSD-3-Clause | all |
| [backtrace](https://github.com/rust-lang/backtrace-rs) | 0.3.76 | Apache-2.0 OR MIT | all |
| [base16ct](https://github.com/RustCrypto/formats) | 1.0.0 | Apache-2.0 OR MIT | all |
| [base62](https://github.com/fbernier/base62) | 2.2.4 | MIT | all |
| [base64](https://github.com/marshallpierce/rust-base64) | 0.22.1 | Apache-2.0 OR MIT | all |
| [base64](https://github.com/marshallpierce/rust-base64) | 0.23.1 | Apache-2.0 OR MIT | all |
| [base64ct](https://github.com/RustCrypto/formats) | 1.8.3 | Apache-2.0 OR MIT | all |
| [bcrypt-pbkdf](https://github.com/RustCrypto/password-hashes) | 0.11.0 | Apache-2.0 OR MIT | all |
| [bit-set](https://github.com/contain-rs/bit-vec) | 0.11.1 | Apache-2.0 OR MIT | all |
| [bit-vec](https://github.com/contain-rs/bit-vec) | 0.10.1 | Apache-2.0 OR MIT | all |
| [bit_field](https://github.com/phil-opp/rust-bit-field) | 0.10.3 | Apache-2.0 OR MIT | all |
| [bitflags](https://github.com/bitflags/bitflags) | 1.3.2 | Apache-2.0 OR MIT | all |
| [bitflags](https://github.com/bitflags/bitflags) | 2.13.4 | Apache-2.0 OR MIT | all |
| [bitstream-io](https://github.com/tuffy/bitstream-io) | 4.10.0 | Apache-2.0 OR MIT | all |
| [blake2](https://github.com/RustCrypto/hashes) | 0.11.0-rc.6 | Apache-2.0 OR MIT | all |
| [block-buffer](https://github.com/RustCrypto/utils) | 0.10.4 | Apache-2.0 OR MIT | Linux |
| [block-buffer](https://github.com/RustCrypto/utils) | 0.12.1 | Apache-2.0 OR MIT | all |
| [block-padding](https://github.com/RustCrypto/utils) | 0.3.3 | Apache-2.0 OR MIT | Linux |
| [block-padding](https://github.com/RustCrypto/utils) | 0.4.2 | Apache-2.0 OR MIT | all |
| [block2](https://github.com/madsmtm/objc2) | 0.5.1 | MIT | macOS |
| [block2](https://github.com/madsmtm/objc2) | 0.6.2 | MIT | macOS |
| [blocking](https://github.com/smol-rs/blocking) | 1.6.2 | Apache-2.0 OR MIT | Linux |
| [blowfish](https://github.com/RustCrypto/block-ciphers) | 0.10.0 | Apache-2.0 OR MIT | all |
| [borsh](https://github.com/near/borsh-rs) | 1.9.0 | Apache-2.0 OR MIT | all |
| [borsh-derive](https://github.com/near/borsh-rs) | 1.9.0 | Apache-2.0 | all |
| [bstr](https://github.com/BurntSushi/bstr) | 1.13.0 | Apache-2.0 OR MIT | all |
| [bumpalo](https://github.com/fitzgen/bumpalo) | 3.20.3 | Apache-2.0 OR MIT | all |
| [bytemuck](https://github.com/Lokathor/bytemuck) | 1.25.2 | Apache-2.0 OR MIT OR Zlib | all |
| [bytemuck_derive](https://github.com/Lokathor/bytemuck) | 1.12.0 | Apache-2.0 OR MIT OR Zlib | all |
| [byteorder](https://github.com/BurntSushi/byteorder) | 1.5.0 | MIT OR Unlicense | all |
| [byteorder-lite](https://github.com/image-rs/byteorder-lite) | 0.1.0 | MIT OR Unlicense | all |
| [bytes](https://github.com/tokio-rs/bytes) | 1.12.1 | MIT | all |
| [c-enum](https://github.com/Phantomical/c-enum.git) | 0.2.3 | Apache-2.0 OR MIT | Linux |
| [calloop](https://github.com/Smithay/calloop) | 0.14.4 | MIT | Linux |
| [calloop-wayland-source](https://github.com/smithay/calloop-wayland-source) | 0.4.1 | MIT | Linux |
| [cast](https://github.com/japaric/cast.rs) | 0.3.0 | Apache-2.0 OR MIT | all |
| [cbc](https://github.com/RustCrypto/block-modes) | 0.1.2 | Apache-2.0 OR MIT | Linux |
| [cbc](https://github.com/RustCrypto/block-modes) | 0.2.1 | Apache-2.0 OR MIT | all |
| [cfg-if](https://github.com/rust-lang/cfg-if) | 1.0.4 | Apache-2.0 OR MIT | all |
| [chacha20](https://github.com/RustCrypto/stream-ciphers) | 0.10.2 | Apache-2.0 OR MIT | all |
| [chrono](https://github.com/chronotope/chrono) | 0.4.45 | Apache-2.0 OR MIT | all |
| [ciborium](https://github.com/enarx/ciborium) | 0.2.2 | Apache-2.0 | all |
| [ciborium-io](https://github.com/enarx/ciborium) | 0.2.2 | Apache-2.0 | all |
| [ciborium-ll](https://github.com/enarx/ciborium) | 0.2.2 | Apache-2.0 | all |
| [cipher](https://github.com/RustCrypto/traits) | 0.4.4 | Apache-2.0 OR MIT | Linux |
| [cipher](https://github.com/RustCrypto/traits) | 0.5.2 | Apache-2.0 OR MIT | all |
| [clap](https://github.com/clap-rs/clap) | 4.6.10 | Apache-2.0 OR MIT | all |
| [clap_builder](https://github.com/clap-rs/clap) | 4.6.10 | Apache-2.0 OR MIT | all |
| [clap_lex](https://github.com/clap-rs/clap) | 1.1.2 | Apache-2.0 OR MIT | all |
| [cmov](https://github.com/RustCrypto/utils) | 0.5.4 | Apache-2.0 OR MIT | all |
| [codespan-reporting](https://github.com/brendanzab/codespan) | 0.13.1 | Apache-2.0 | Linux |
| [color_quant](https://github.com/image-rs/color_quant.git) | 1.1.0 | MIT | all |
| [colorchoice](https://github.com/rust-cli/anstyle.git) | 1.0.5 | Apache-2.0 OR MIT | all |
| [concurrent-queue](https://github.com/smol-rs/concurrent-queue) | 2.5.0 | Apache-2.0 OR MIT | all |
| [const-oid](https://github.com/RustCrypto/formats) | 0.10.2 | Apache-2.0 OR MIT | all |
| [const-random](https://github.com/tkaitchuck/constrandom) | 0.1.18 | Apache-2.0 OR MIT | all |
| [const-random-macro](https://github.com/tkaitchuck/constrandom) | 0.1.16 | Apache-2.0 OR MIT | all |
| [convert_case](https://github.com/rutrum/convert-case) | 0.10.0 | MIT | all |
| [convert_case](https://github.com/rutrum/convert-case) | 0.11.0 | MIT | all |
| [core-foundation](https://github.com/servo/core-foundation-rs) | 0.10.0 | Apache-2.0 OR MIT | macOS |
| [core-foundation-sys](https://github.com/servo/core-foundation-rs) | 0.8.7 | Apache-2.0 OR MIT | macOS |
| [core-graphics](https://github.com/servo/core-foundation-rs) | 0.24.0 | Apache-2.0 OR MIT | macOS |
| [core-graphics-types](https://github.com/servo/core-foundation-rs) | 0.2.0 | Apache-2.0 OR MIT | macOS |
| [core-text](https://github.com/servo/core-foundation-rs) | 21.0.0 | Apache-2.0 OR MIT | macOS |
| [core_detect](https://github.com/thomcc/core_detect) | 1.0.0 | Apache-2.0 OR MIT | all |
| [core_maths](https://github.com/robertbastian/core_maths) | 0.1.1 | MIT | all |
| [cosmic-text](https://github.com/pop-os/cosmic-text) | 0.19.0 | Apache-2.0 OR MIT | Linux |
| [cpubits](https://github.com/RustCrypto/utils) | 0.1.1 | Apache-2.0 OR MIT | all |
| [cpufeatures](https://github.com/RustCrypto/utils) | 0.2.17 | Apache-2.0 OR MIT | Linux |
| [cpufeatures](https://github.com/RustCrypto/utils) | 0.3.0 | Apache-2.0 OR MIT | all |
| [crc32fast](https://github.com/srijs/rust-crc32fast) | 1.5.0 | Apache-2.0 OR MIT | all |
| [criterion](https://github.com/criterion-rs/criterion.rs) | 0.8.2 | Apache-2.0 OR MIT | all |
| [criterion-plot](https://github.com/criterion-rs/criterion.rs) | 0.8.2 | Apache-2.0 OR MIT | all |
| [crossbeam-deque](https://github.com/crossbeam-rs/crossbeam) | 0.8.7 | Apache-2.0 OR MIT | all |
| [crossbeam-epoch](https://github.com/crossbeam-rs/crossbeam) | 0.9.20 | Apache-2.0 OR MIT | all |
| [crossbeam-queue](https://github.com/crossbeam-rs/crossbeam) | 0.3.13 | Apache-2.0 OR MIT | all |
| [crossbeam-utils](https://github.com/crossbeam-rs/crossbeam) | 0.8.22 | Apache-2.0 OR MIT | all |
| [crunchy](https://github.com/eira-fransham/crunchy) | 0.2.4 | MIT | all |
| [crypto-bigint](https://github.com/RustCrypto/crypto-bigint) | 0.7.9 | Apache-2.0 OR MIT | all |
| [crypto-common](https://github.com/RustCrypto/traits) | 0.1.7 | Apache-2.0 OR MIT | Linux |
| [crypto-common](https://github.com/RustCrypto/traits) | 0.2.2 | Apache-2.0 OR MIT | all |
| [crypto-primes](https://github.com/entropyxyz/crypto-primes) | 0.7.2 | Apache-2.0 OR MIT | all |
| [ctor](https://github.com/mmastrac/linktime) | 1.0.13 | Apache-2.0 OR MIT | macOS |
| [ctr](https://github.com/RustCrypto/block-modes) | 0.10.1 | Apache-2.0 OR MIT | all |
| [ctutils](https://github.com/RustCrypto/utils) | 0.4.5 | Apache-2.0 OR MIT | all |
| [cursor-icon](https://github.com/rust-windowing/cursor-icon) | 1.2.0 | Apache-2.0 OR MIT OR Zlib | all |
| [curve25519-dalek](https://github.com/dalek-cryptography/curve25519-dalek/tree/main/curve25519-dalek) | 5.1.0 | BSD-3-Clause | all |
| [curve25519-dalek-derive](https://github.com/dalek-cryptography/curve25519-dalek) | 0.1.1 | Apache-2.0 OR MIT | all |
| [dashmap](https://github.com/xacrimon/dashmap) | 6.2.1 | MIT | all |
| [data-encoding](https://github.com/ia0/data-encoding) | 2.11.0 | MIT | all |
| [data-url](https://github.com/servo/rust-url) | 0.3.2 | Apache-2.0 OR MIT | all |
| [defmt](https://github.com/knurling-rs/defmt) | 1.1.1 | Apache-2.0 OR MIT | all |
| [defmt-macros](https://github.com/knurling-rs/defmt) | 1.1.1 | Apache-2.0 OR MIT | all |
| [defmt-parser](https://github.com/knurling-rs/defmt) | 1.0.0 | Apache-2.0 OR MIT | all |
| [delegate](https://github.com/kobzol/rust-delegate) | 0.13.5 | Apache-2.0 OR MIT | all |
| [der](https://github.com/RustCrypto/formats) | 0.8.1 | Apache-2.0 OR MIT | all |
| [derive_more](https://github.com/JelteF/derive_more) | 2.1.1 | MIT | all |
| [derive_more-impl](https://github.com/JelteF/derive_more) | 2.1.1 | MIT | all |
| [des](https://github.com/RustCrypto/block-ciphers) | 0.9.0 | Apache-2.0 OR MIT | all |
| [digest](https://github.com/RustCrypto/traits) | 0.10.7 | Apache-2.0 OR MIT | Linux |
| [digest](https://github.com/RustCrypto/traits) | 0.11.3 | Apache-2.0 OR MIT | all |
| [directories](https://github.com/soc/directories-rs) | 6.0.0 | Apache-2.0 OR MIT | all |
| [dirs](https://github.com/soc/dirs-rs) | 6.0.0 | Apache-2.0 OR MIT | Linux, macOS |
| [dirs-sys](https://github.com/dirs-dev/dirs-sys-rs) | 0.5.0 | Apache-2.0 OR MIT | all |
| [dispatch2](https://github.com/madsmtm/objc2) | 0.3.1 | Apache-2.0 OR MIT OR Zlib | macOS |
| [displaydoc](https://github.com/yaahc/displaydoc) | 0.2.6 | Apache-2.0 OR MIT | all |
| [dlib](https://github.com/elinorbgr/dlib) | 0.5.3 | MIT | Linux |
| [document-features](https://github.com/slint-ui/document-features) | 0.2.12 | Apache-2.0 OR MIT | Linux |
| [downcast-rs](https://github.com/marcianx/downcast-rs) | 1.2.1 | Apache-2.0 OR MIT | Linux, Windows |
| [dunce](https://gitlab.com/kornelski/dunce) | 1.0.5 | Apache-2.0 OR CC0-1.0 OR MIT-0 | Windows |
| [dyn-clone](https://github.com/dtolnay/dyn-clone) | 1.0.20 | Apache-2.0 OR MIT | all |
| [ecdsa](https://github.com/RustCrypto/signatures) | 0.17.1 | Apache-2.0 OR MIT | all |
| [ed25519](https://github.com/RustCrypto/signatures) | 3.0.0 | Apache-2.0 OR MIT | all |
| [ed25519-dalek](https://github.com/dalek-cryptography/curve25519-dalek/tree/main/ed25519-dalek) | 3.0.0 | BSD-3-Clause | all |
| [either](https://github.com/rayon-rs/either) | 1.17.0 | Apache-2.0 OR MIT | all |
| [elliptic-curve](https://github.com/RustCrypto/traits) | 0.14.3 | Apache-2.0 OR MIT | all |
| [encoding_rs](https://github.com/hsivonen/encoding_rs) | 0.8.35 | (Apache-2.0 OR MIT) AND BSD-3-Clause | all |
| [encoding_rs_io](https://github.com/BurntSushi/encoding_rs_io) | 0.1.7 | Apache-2.0 OR MIT | all |
| [endi](https://github.com/zeenix/endi) | 1.1.1 | MIT | Linux |
| [enum_dispatch](https://gitlab.com/antonok/enum_dispatch) | 0.3.13 | Apache-2.0 OR MIT | all |
| [enumflags2](https://github.com/meithecatte/enumflags2) | 0.7.12 | Apache-2.0 OR MIT | Linux |
| [enumflags2_derive](https://github.com/meithecatte/enumflags2) | 0.7.12 | Apache-2.0 OR MIT | Linux |
| [enumn](https://github.com/dtolnay/enumn) | 0.1.14 | Apache-2.0 OR MIT | all |
| [env_filter](https://github.com/rust-cli/env_logger) | 2.0.0 | Apache-2.0 OR MIT | all |
| [env_logger](https://github.com/rust-cli/env_logger) | 0.11.11 | Apache-2.0 OR MIT | all |
| [equator](https://github.com/sarah-ek/equator/) | 0.4.2 | MIT | all |
| [equator-macro](https://github.com/sarah-ek/equator/) | 0.4.2 | MIT | all |
| [equivalent](https://github.com/indexmap-rs/equivalent) | 1.0.2 | Apache-2.0 OR MIT | all |
| [errno](https://github.com/lambda-fairy/rust-errno) | 0.3.14 | Apache-2.0 OR MIT | Linux, macOS |
| [etagere](https://github.com/nical/etagere) | 0.2.15 | Apache-2.0 OR MIT | all |
| [euclid](https://github.com/servo/euclid) | 0.22.14 | Apache-2.0 OR MIT | all |
| [event-listener](https://github.com/smol-rs/event-listener) | 5.4.2 | Apache-2.0 OR MIT | all |
| [event-listener-strategy](https://github.com/smol-rs/event-listener-strategy) | 0.5.4 | Apache-2.0 OR MIT | all |
| [exr](https://github.com/johannesvollmer/exrs) | 1.74.2 | BSD-3-Clause | all |
| [fastrand](https://github.com/smol-rs/fastrand) | 2.5.0 | Apache-2.0 OR MIT | all |
| [fax](https://github.com/pdf-rs/fax) | 0.2.7 | MIT | all |
| [fdeflate](https://github.com/image-rs/fdeflate) | 0.3.7 | Apache-2.0 OR MIT | all |
| [ff](https://github.com/zkcrypto/ff) | 0.14.0 | Apache-2.0 OR MIT | all |
| [filedescriptor](https://github.com/wezterm/wezterm) | 0.8.3 | MIT | Linux, Windows |
| [fixedbitset](https://github.com/petgraph/fixedbitset) | 0.5.7 | Apache-2.0 OR MIT | all |
| [flate2](https://github.com/rust-lang/flate2-rs) | 1.1.9 | Apache-2.0 OR MIT | all |
| [float-cmp](https://github.com/mikedilger/float-cmp) | 0.9.0 | MIT | all |
| [float-ord](https://github.com/notriddle/rust-float-ord) | 0.3.2 | Apache-2.0 OR MIT | Linux, macOS |
| [flume](https://github.com/zesterer/flume) | 0.12.0 | Apache-2.0 OR MIT | all |
| [fnv](https://github.com/servo/rust-fnv) | 1.0.7 | Apache-2.0 OR MIT | all |
| [foldhash](https://github.com/orlp/foldhash) | 0.2.0 | Zlib | all |
| [font-types](https://github.com/googlefonts/fontations) | 0.11.3 | Apache-2.0 OR MIT | Linux |
| [font-types](https://github.com/googlefonts/fontations) | 0.12.4 | Apache-2.0 OR MIT | all |
| [fontconfig-parser](https://github.com/Riey/fontconfig-parser) | 0.5.8 | MIT | Linux |
| [fontdb](https://github.com/RazrFalcon/fontdb) | 0.23.0 | MIT | Linux |
| [fontdb](https://github.com/RazrFalcon/fontdb) | 0.24.0 | MIT | all |
| [foreign-types](https://github.com/sfackler/foreign-types) | 0.5.0 | Apache-2.0 OR MIT | macOS |
| [foreign-types-macros](https://github.com/sfackler/foreign-types) | 0.2.4 | Apache-2.0 OR MIT | macOS |
| [foreign-types-shared](https://github.com/sfackler/foreign-types) | 0.3.1 | Apache-2.0 OR MIT | macOS |
| [form_urlencoded](https://github.com/servo/rust-url) | 1.2.3 | Apache-2.0 OR MIT | all |
| [freetype-sys](https://github.com/PistonDevelopers/freetype-sys.git) | 0.20.1 | MIT | Linux |
| [futures](https://github.com/rust-lang/futures-rs) | 0.3.34 | Apache-2.0 OR MIT | all |
| [futures-channel](https://github.com/rust-lang/futures-rs) | 0.3.34 | Apache-2.0 OR MIT | all |
| [futures-concurrency](https://github.com/yoshuawuyts/futures-concurrency) | 7.7.1 | Apache-2.0 OR MIT | all |
| [futures-core](https://github.com/rust-lang/futures-rs) | 0.3.34 | Apache-2.0 OR MIT | all |
| [futures-executor](https://github.com/rust-lang/futures-rs) | 0.3.34 | Apache-2.0 OR MIT | all |
| [futures-io](https://github.com/rust-lang/futures-rs) | 0.3.34 | Apache-2.0 OR MIT | all |
| [futures-lite](https://github.com/smol-rs/futures-lite) | 2.6.1 | Apache-2.0 OR MIT | all |
| [futures-macro](https://github.com/rust-lang/futures-rs) | 0.3.34 | Apache-2.0 OR MIT | all |
| [futures-sink](https://github.com/rust-lang/futures-rs) | 0.3.34 | Apache-2.0 OR MIT | all |
| [futures-task](https://github.com/rust-lang/futures-rs) | 0.3.34 | Apache-2.0 OR MIT | all |
| [futures-util](https://github.com/rust-lang/futures-rs) | 0.3.34 | Apache-2.0 OR MIT | all |
| [generic-array](https://github.com/fizyk20/generic-array.git) | 0.14.7 | MIT | Linux |
| [generic-array](https://github.com/fizyk20/generic-array.git) | 1.4.4 | MIT | all |
| [gethostname](https://codeberg.org/swsnr/gethostname.rs.git) | 1.1.0 | Apache-2.0 | Linux |
| [getrandom](https://github.com/rust-random/getrandom) | 0.2.17 | Apache-2.0 OR MIT | all |
| [getrandom](https://github.com/rust-random/getrandom) | 0.3.4 | Apache-2.0 OR MIT | all |
| [getrandom](https://github.com/rust-random/getrandom) | 0.4.3 | Apache-2.0 OR MIT | all |
| [ghash](https://github.com/RustCrypto/universal-hashes) | 0.6.0 | Apache-2.0 OR MIT | all |
| [gif](https://github.com/image-rs/image-gif) | 0.14.2 | Apache-2.0 OR MIT | all |
| [gimli](https://github.com/gimli-rs/gimli) | 0.32.3 | Apache-2.0 OR MIT | Linux, macOS |
| [glob](https://github.com/rust-lang/glob) | 0.3.4 | Apache-2.0 OR MIT | all |
| [globset](https://github.com/BurntSushi/ripgrep/tree/master/crates/globset) | 0.4.19 | MIT OR Unlicense | all |
| [globwalk](https://github.com/gilnaa/globwalk) | 0.8.1 | MIT | all |
| [glow](https://github.com/grovesNL/glow) | 0.18.0 | Apache-2.0 OR MIT OR Zlib | Linux |
| [gpu-allocator](https://github.com/Traverse-Research/gpu-allocator) | 0.28.0 | Apache-2.0 OR MIT | Linux |
| [gpui](https://github.com/zed-industries/gpui) | 0.3.0 | Apache-2.0 | all |
| [gpui-macros](https://github.com/zed-industries/gpui) | 0.3.0 | Apache-2.0 | all |
| [gpui_bench_metrics](https://github.com/zed-industries/gpui) | 0.3.0 | Apache-2.0 | all |
| [gpui_derive_refineable](https://github.com/zed-industries/gpui) | 0.3.0 | Apache-2.0 | all |
| [gpui_http_client](https://github.com/zed-industries/gpui) | 0.3.0 | Apache-2.0 | all |
| [gpui_platform](https://github.com/zed-industries/gpui) | 0.3.0 | Apache-2.0 | all |
| [gpui_platform_apple](https://github.com/zed-industries/gpui) | 0.3.0 | Apache-2.0 | macOS |
| [gpui_platform_linux](https://github.com/zed-industries/gpui) | 0.3.0 | Apache-2.0 | Linux |
| [gpui_platform_macos](https://github.com/zed-industries/gpui) | 0.3.0 | Apache-2.0 | macOS |
| [gpui_platform_windows](https://github.com/zed-industries/gpui) | 0.3.0 | Apache-2.0 | Windows |
| [gpui_refineable](https://github.com/zed-industries/gpui) | 0.3.0 | Apache-2.0 | all |
| [gpui_renderer_d3d11](https://github.com/zed-industries/gpui) | 0.3.0 | Apache-2.0 | Windows |
| [gpui_renderer_wgpu](https://github.com/zed-industries/gpui) | 0.3.0 | Apache-2.0 | Linux |
| [gpui_scheduler](https://github.com/zed-industries/gpui) | 0.3.0 | Apache-2.0 | all |
| [gpui_shared_string](https://github.com/zed-industries/gpui) | 0.3.0 | Apache-2.0 | all |
| [gpui_sum_tree](https://github.com/zed-industries/gpui) | 0.3.0 | Apache-2.0 | all |
| [gpui_util](https://github.com/zed-industries/gpui) | 0.3.0 | Apache-2.0 | all |
| [granit-parser](https://github.com/bourumir-wyngs/granit-parser) | 0.0.7 | Apache-2.0 OR MIT | all |
| [group](https://github.com/zkcrypto/group) | 0.14.0 | Apache-2.0 OR MIT | all |
| [half](https://github.com/VoidStarKat/half-rs) | 2.7.1 | Apache-2.0 OR MIT | all |
| [harfrust](https://github.com/harfbuzz/harfrust) | 0.12.0 | MIT | all |
| [harfrust](https://github.com/harfbuzz/harfrust) | 0.5.2 | MIT | Linux |
| [hash32](https://github.com/japaric/hash32) | 0.3.1 | Apache-2.0 OR MIT | all |
| [hashbrown](https://github.com/rust-lang/hashbrown) | 0.14.5 | Apache-2.0 OR MIT | all |
| [hashbrown](https://github.com/rust-lang/hashbrown) | 0.16.1 | Apache-2.0 OR MIT | all |
| [hashbrown](https://github.com/rust-lang/hashbrown) | 0.17.1 | Apache-2.0 OR MIT | all |
| [heapless](https://github.com/rust-embedded/heapless) | 0.9.3 | Apache-2.0 OR MIT | all |
| [heck](https://github.com/withoutboats/heck) | 0.5.0 | Apache-2.0 OR MIT | all |
| [hex](https://github.com/KokaKiwi/rust-hex) | 0.4.3 | Apache-2.0 OR MIT | all |
| [hex-literal](https://github.com/RustCrypto/utils) | 1.1.0 | Apache-2.0 OR MIT | all |
| [hkdf](https://github.com/RustCrypto/KDFs/) | 0.12.4 | Apache-2.0 OR MIT | Linux |
| [hkdf](https://github.com/RustCrypto/KDFs/) | 0.13.0 | Apache-2.0 OR MIT | all |
| [hmac](https://github.com/RustCrypto/MACs) | 0.12.1 | Apache-2.0 OR MIT | Linux |
| [hmac](https://github.com/RustCrypto/MACs) | 0.13.0 | Apache-2.0 OR MIT | all |
| [home](https://github.com/rust-lang/cargo) | 0.5.12 | Apache-2.0 OR MIT | all |
| [http](https://github.com/hyperium/http) | 1.4.2 | Apache-2.0 OR MIT | all |
| [http-body](https://github.com/hyperium/http-body) | 1.1.0 | MIT | all |
| [httparse](https://github.com/seanmonstar/httparse) | 1.10.1 | Apache-2.0 OR MIT | all |
| [hybrid-array](https://github.com/RustCrypto/hybrid-array) | 0.4.13 | Apache-2.0 OR MIT | all |
| [iana-time-zone](https://github.com/strawlab/iana-time-zone) | 0.1.65 | Apache-2.0 OR MIT | Linux, macOS |
| [icu_collections](https://github.com/unicode-org/icu4x) | 2.4.0 | Unicode-3.0 | all |
| [icu_locale_core](https://github.com/unicode-org/icu4x) | 2.4.0 | Unicode-3.0 | all |
| [icu_locale_fallback](https://github.com/unicode-org/icu4x) | 2.4.0 | Unicode-3.0 | all |
| [icu_locale_fallback_data](https://github.com/unicode-org/icu4x) | 2.4.0 | Unicode-3.0 | all |
| [icu_normalizer](https://github.com/unicode-org/icu4x) | 2.4.0 | Unicode-3.0 | all |
| [icu_normalizer_data](https://github.com/unicode-org/icu4x) | 2.4.0 | Unicode-3.0 | all |
| [icu_properties](https://github.com/unicode-org/icu4x) | 2.4.0 | Unicode-3.0 | all |
| [icu_properties_data](https://github.com/unicode-org/icu4x) | 2.4.0 | Unicode-3.0 | all |
| [icu_provider](https://github.com/unicode-org/icu4x) | 2.4.0 | Unicode-3.0 | all |
| [icu_segmenter](https://github.com/unicode-org/icu4x) | 2.4.0 | Unicode-3.0 | all |
| [icu_segmenter_data](https://github.com/unicode-org/icu4x) | 2.4.0 | Unicode-3.0 | all |
| [idna](https://github.com/servo/rust-url/) | 1.1.0 | Apache-2.0 OR MIT | all |
| [idna_adapter](https://github.com/hsivonen/idna_adapter) | 1.2.2 | Apache-2.0 OR MIT | all |
| [ignore](https://github.com/BurntSushi/ripgrep/tree/master/crates/ignore) | 0.4.31 | MIT OR Unlicense | all |
| [image](https://github.com/image-rs/image) | 0.25.10 | Apache-2.0 OR MIT | all |
| [image-webp](https://github.com/image-rs/image-webp) | 0.2.4 | Apache-2.0 OR MIT | all |
| [imagesize](https://github.com/Roughsketch/imagesize) | 0.15.0 | MIT | all |
| [imgref](https://github.com/kornelski/imgref) | 1.12.2 | Apache-2.0 OR CC0-1.0 | all |
| [indexmap](https://github.com/indexmap-rs/indexmap) | 2.14.0 | Apache-2.0 OR MIT | all |
| [inout](https://github.com/RustCrypto/utils) | 0.1.4 | Apache-2.0 OR MIT | Linux |
| [inout](https://github.com/RustCrypto/utils) | 0.2.2 | Apache-2.0 OR MIT | all |
| [inventory](https://github.com/dtolnay/inventory) | 0.3.24 | Apache-2.0 OR MIT | all |
| [is-docker](https://github.com/TheLarkInn/is-docker) | 0.2.0 | MIT | Linux |
| [is-wsl](https://github.com/TheLarkInn/is-wsl) | 0.4.0 | MIT | Linux |
| [is_terminal_polyfill](https://github.com/polyfill-rs/is_terminal_polyfill) | 1.70.2 | Apache-2.0 OR MIT | all |
| [itertools](https://github.com/rust-itertools/itertools) | 0.11.0 | Apache-2.0 OR MIT | all |
| [itertools](https://github.com/rust-itertools/itertools) | 0.13.0 | Apache-2.0 OR MIT | all |
| [itertools](https://github.com/rust-itertools/itertools) | 0.14.0 | Apache-2.0 OR MIT | all |
| [itoa](https://github.com/dtolnay/itoa) | 1.0.18 | Apache-2.0 OR MIT | all |
| [jiff](https://github.com/BurntSushi/jiff) | 0.2.35 | MIT OR Unlicense | all |
| [jiff-core](https://github.com/BurntSushi/jiff) | 0.1.0 | MIT OR Unlicense | all |
| [jiff-static](https://github.com/BurntSushi/jiff) | 0.2.35 | MIT OR Unlicense | all |
| [jiff-tzdb](https://github.com/BurntSushi/jiff) | 0.1.10 | MIT OR Unlicense | Windows |
| [jiff-tzdb-platform](https://github.com/BurntSushi/jiff) | 0.1.3 | MIT OR Unlicense | Windows |
| [keccak](https://github.com/RustCrypto/sponges) | 0.2.0 | Apache-2.0 OR MIT | all |
| [kem](https://github.com/RustCrypto/traits) | 0.3.0 | Apache-2.0 OR MIT | all |
| [keyring](https://github.com/open-source-cooperative/keyring-rs) | 4.1.5 | Apache-2.0 OR MIT | all |
| [keyring-core](https://github.com/open-source-cooperative/keyring-core.git) | 1.0.0 | Apache-2.0 OR MIT | all |
| [khronos-egl](https://github.com/timothee-haudebourg/khronos-egl) | 6.0.0 | Apache-2.0 OR MIT | Linux |
| [kurbo](https://github.com/linebender/kurbo) | 0.13.1 | Apache-2.0 OR MIT | all |
| [lazy_static](https://github.com/rust-lang-nursery/lazy-static.rs) | 1.5.0 | Apache-2.0 OR MIT | all |
| [lebe](https://github.com/johannesvollmer/lebe) | 0.5.3 | BSD-3-Clause | all |
| [libc](https://github.com/rust-lang/libc) | 0.2.192 | Apache-2.0 OR MIT | all |
| [libloading](https://github.com/nagisa/rust_libloading/) | 0.8.9 | ISC | Linux |
| [libm](https://github.com/rust-lang/compiler-builtins) | 0.2.16 | MIT | all |
| [linebender_resource_handle](https://github.com/linebender/raw_resource_handle) | 0.1.1 | Apache-2.0 OR MIT | Linux |
| [link-section](https://github.com/mmastrac/linktime) | 0.19.3 | Apache-2.0 OR MIT | macOS |
| [linktime-proc-macro](https://github.com/mmastrac/linktime) | 0.2.3 | Apache-2.0 OR MIT | macOS |
| [linux-raw-sys](https://github.com/sunfishcode/linux-raw-sys) | 0.12.1 | Apache-2.0 OR Apache-2.0 WITH LLVM-exception OR MIT | Linux |
| [litemap](https://github.com/unicode-org/icu4x) | 0.8.2 | Unicode-3.0 | all |
| [litrs](https://github.com/LukasKalbertodt/litrs) | 1.0.0 | Apache-2.0 OR MIT | Linux |
| [lock_api](https://github.com/Amanieu/parking_lot) | 0.4.14 | Apache-2.0 OR MIT | all |
| [log](https://github.com/rust-lang/log) | 0.4.33 | Apache-2.0 OR MIT | all |
| [loop9](https://gitlab.com/kornelski/loop9.git) | 0.1.5 | MIT | all |
| [lyon_geom](https://github.com/nical/lyon) | 1.0.19 | Apache-2.0 OR MIT | all |
| [lyon_path](https://github.com/nical/lyon) | 1.0.19 | Apache-2.0 OR MIT | all |
| [mach2](https://github.com/JohnTitor/mach2) | 0.6.0 | Apache-2.0 OR BSD-2-Clause OR MIT | macOS |
| [macro_rules_attribute](https://github.com/danielhenrymantilla/macro_rules_attribute-rs) | 0.2.3 | Apache-2.0 OR MIT OR Zlib | Linux |
| [macro_rules_attribute-proc_macro](https://github.com/danielhenrymantilla/macro_rules_attribute-rs) | 0.2.3 | Apache-2.0 OR MIT OR Zlib | Linux |
| [maybe-rayon](https://github.com/shssoichiro/maybe-rayon) | 0.1.1 | MIT | all |
| [md-5](https://github.com/RustCrypto/hashes) | 0.11.0 | Apache-2.0 OR MIT | Linux |
| [md5](https://github.com/stainless-steel/md5) | 0.8.1 | Apache-2.0 OR MIT | all |
| [memchr](https://github.com/BurntSushi/memchr) | 2.8.3 | MIT OR Unlicense | all |
| [memmap2](https://github.com/RazrFalcon/memmap2-rs) | 0.9.11 | Apache-2.0 OR MIT | all |
| [memoffset](https://github.com/Gilnaa/memoffset) | 0.9.1 | MIT | Linux |
| [miniz_oxide](https://github.com/Frommi/miniz_oxide/tree/master/miniz_oxide) | 0.8.9 | Apache-2.0 OR MIT OR Zlib | all |
| [mio](https://github.com/tokio-rs/mio) | 1.2.2 | MIT | all |
| [miow](https://github.com/yoshuawuyts/miow) | 0.6.1 | Apache-2.0 OR MIT | Windows |
| [ml-kem](https://github.com/RustCrypto/KEMs) | 0.3.2 | Apache-2.0 OR MIT | all |
| [module-lattice](https://github.com/RustCrypto/KEMs) | 0.2.3 | Apache-2.0 OR MIT | all |
| [moxcms](https://github.com/awxkee/moxcms.git) | 0.8.1 | Apache-2.0 OR BSD-3-Clause | all |
| [naga](https://github.com/gfx-rs/wgpu) | 31.0.1 | Apache-2.0 OR MIT | Linux |
| [naga-types](https://github.com/gfx-rs/wgpu) | 31.0.1 | Apache-2.0 OR MIT | Linux |
| [new_debug_unreachable](https://github.com/mbrubeck/rust-debug-unreachable) | 1.0.6 | MIT | all |
| [nix](https://github.com/nix-rust/nix) | 0.28.0 | MIT | Windows |
| [nix](https://github.com/nix-rust/nix) | 0.31.3 | MIT | Linux, macOS |
| [no_std_io2](https://github.com/wcampbell0x2a/no-std-io2) | 0.9.4 | Apache-2.0 OR MIT | all |
| [nohash-hasher](https://github.com/paritytech/nohash-hasher) | 0.2.0 | Apache-2.0 OR MIT | all |
| [nom](https://github.com/rust-bakery/nom) | 8.0.0 | MIT | all |
| [noop_proc_macro](https://github.com/lu-zero/noop_proc_macro) | 0.3.0 | MIT | all |
| [normpath](https://github.com/dylni/normpath) | 1.5.1 | Apache-2.0 OR MIT | all |
| [notify-rust](https://github.com/hoodie/notify-rust) | 4.18.0 | Apache-2.0 OR MIT | Linux |
| [ntapi](https://github.com/MSxDOS/ntapi) | 0.4.3 | Apache-2.0 OR MIT | Windows |
| [num](https://github.com/rust-num/num) | 0.4.3 | Apache-2.0 OR MIT | Linux |
| [num-bigint](https://github.com/rust-num/num-bigint) | 0.4.8 | Apache-2.0 OR MIT | all |
| [num-bigint](https://github.com/rust-num/num-bigint) | 0.5.1 | Apache-2.0 OR MIT | all |
| [num-bigint-dig](https://github.com/dignifiedquire/num-bigint) | 0.9.1 | Apache-2.0 OR MIT | Linux |
| [num-complex](https://github.com/rust-num/num-complex) | 0.4.6 | Apache-2.0 OR MIT | all |
| [num-derive](https://github.com/rust-num/num-derive) | 0.4.2 | Apache-2.0 OR MIT | all |
| [num-integer](https://github.com/rust-num/num-integer) | 0.1.46 | Apache-2.0 OR MIT | all |
| [num-iter](https://github.com/rust-num/num-iter) | 0.1.46 | Apache-2.0 OR MIT | Linux |
| [num-rational](https://github.com/rust-num/num-rational) | 0.4.2 | Apache-2.0 OR MIT | all |
| [num-traits](https://github.com/rust-num/num-traits) | 0.2.19 | Apache-2.0 OR MIT | all |
| [num_cpus](https://github.com/seanmonstar/num_cpus) | 1.17.0 | Apache-2.0 OR MIT | all |
| [objc-sys](https://github.com/madsmtm/objc2) | 0.3.5 | MIT | macOS |
| [objc2](https://github.com/madsmtm/objc2) | 0.5.2 | MIT | macOS |
| [objc2](https://github.com/madsmtm/objc2) | 0.6.4 | MIT | macOS |
| [objc2-app-kit](https://github.com/madsmtm/objc2) | 0.2.2 | MIT | macOS |
| [objc2-app-kit](https://github.com/madsmtm/objc2) | 0.3.2 | Apache-2.0 OR MIT OR Zlib | macOS |
| [objc2-core-data](https://github.com/madsmtm/objc2) | 0.2.2 | MIT | macOS |
| [objc2-core-foundation](https://github.com/madsmtm/objc2) | 0.3.2 | Apache-2.0 OR MIT OR Zlib | macOS |
| [objc2-core-graphics](https://github.com/madsmtm/objc2) | 0.3.2 | Apache-2.0 OR MIT OR Zlib | macOS |
| [objc2-core-image](https://github.com/madsmtm/objc2) | 0.2.2 | MIT | macOS |
| [objc2-core-text](https://github.com/madsmtm/objc2) | 0.3.2 | Apache-2.0 OR MIT OR Zlib | macOS |
| [objc2-core-video](https://github.com/madsmtm/objc2) | 0.3.2 | Apache-2.0 OR MIT OR Zlib | macOS |
| [objc2-encode](https://github.com/madsmtm/objc2) | 4.1.0 | MIT | macOS |
| [objc2-foundation](https://github.com/madsmtm/objc2) | 0.2.2 | MIT | macOS |
| [objc2-foundation](https://github.com/madsmtm/objc2) | 0.3.2 | MIT | macOS |
| [objc2-io-surface](https://github.com/madsmtm/objc2) | 0.3.2 | Apache-2.0 OR MIT OR Zlib | macOS |
| [objc2-metal](https://github.com/madsmtm/objc2) | 0.2.2 | MIT | macOS |
| [objc2-metal](https://github.com/madsmtm/objc2) | 0.3.2 | Apache-2.0 OR MIT OR Zlib | macOS |
| [objc2-quartz-core](https://github.com/madsmtm/objc2) | 0.2.2 | MIT | macOS |
| [objc2-quartz-core](https://github.com/madsmtm/objc2) | 0.3.2 | Apache-2.0 OR MIT OR Zlib | macOS |
| [objc2-security](https://github.com/madsmtm/objc2) | 0.3.2 | Apache-2.0 OR MIT OR Zlib | macOS |
| [objc2-uniform-type-identifiers](https://github.com/madsmtm/objc2) | 0.3.2 | Apache-2.0 OR MIT OR Zlib | macOS |
| [objc2-user-notifications](https://github.com/madsmtm/objc2) | 0.3.2 | Apache-2.0 OR MIT OR Zlib | macOS |
| [object](https://github.com/gimli-rs/object) | 0.37.3 | Apache-2.0 OR MIT | Linux, macOS |
| [once_cell](https://github.com/matklad/once_cell) | 1.21.4 | Apache-2.0 OR MIT | all |
| [once_cell_polyfill](https://github.com/polyfill-rs/once_cell_polyfill) | 1.70.2 | Apache-2.0 OR MIT | Windows |
| [oo7](https://github.com/linux-credentials/oo7) | 0.7.3 | MIT | Linux |
| [oorandom](https://hg.sr.ht/~icefox/oorandom) | 11.1.5 | MIT | all |
| [open](https://github.com/Byron/open-rs) | 5.4.1 | MIT | Linux |
| [option-ext](https://github.com/soc/option-ext.git) | 0.2.0 | MPL-2.0 | all |
| [ordered-float](https://github.com/reem/rust-ordered-float) | 5.5.0 | MIT | Linux |
| [ordered-stream](https://github.com/danieldg/ordered-stream) | 0.2.0 | Apache-2.0 OR MIT | Linux |
| [p256](https://github.com/RustCrypto/elliptic-curves) | 0.14.0 | Apache-2.0 OR MIT | all |
| [p384](https://github.com/RustCrypto/elliptic-curves) | 0.14.0 | Apache-2.0 OR MIT | all |
| [p521](https://github.com/RustCrypto/elliptic-curves) | 0.14.1 | Apache-2.0 OR MIT | all |
| [page_size](https://github.com/Elzair/page_size_rs) | 0.6.0 | Apache-2.0 OR MIT | all |
| [pageant](https://github.com/warp-tech/russh) | 0.2.1 | Apache-2.0 | Windows |
| [parking](https://github.com/smol-rs/parking) | 2.2.1 | Apache-2.0 OR MIT | all |
| [parking_lot](https://github.com/Amanieu/parking_lot) | 0.12.5 | Apache-2.0 OR MIT | all |
| [parking_lot_core](https://github.com/Amanieu/parking_lot) | 0.9.12 | Apache-2.0 OR MIT | all |
| [password-hash](https://github.com/RustCrypto/traits) | 0.6.1 | Apache-2.0 OR MIT | all |
| [paste](https://github.com/dtolnay/paste) | 1.0.15 | Apache-2.0 OR MIT | all |
| [pastey](https://github.com/as1100k/pastey) | 0.1.1 | Apache-2.0 OR MIT | all |
| [pastey](https://github.com/as1100k/pastey) | 0.2.3 | Apache-2.0 OR MIT | Linux |
| [pathfinder_geometry](https://github.com/servo/pathfinder) | 0.5.1 | Apache-2.0 OR MIT | Linux, macOS |
| [pathfinder_simd](https://github.com/servo/pathfinder) | 0.5.6 | Apache-2.0 OR MIT | Linux, macOS |
| [pbkdf2](https://github.com/RustCrypto/password-hashes) | 0.13.0 | Apache-2.0 OR MIT | all |
| [pem-rfc7468](https://github.com/RustCrypto/formats) | 1.0.0 | Apache-2.0 OR MIT | all |
| [percent-encoding](https://github.com/servo/rust-url/) | 2.3.2 | Apache-2.0 OR MIT | all |
| [perf-event-data](https://github.com/Phantomical/perf-event-data.git) | 0.1.8 | Apache-2.0 OR MIT | Linux |
| [perf-event-open-sys2](https://github.com/Phantomical/perf-event.git) | 5.0.6 | Apache-2.0 OR MIT | Linux |
| [perf-event2](https://github.com/Phantomical/perf-event.git) | 0.7.4 | Apache-2.0 OR MIT | Linux |
| [phc](https://github.com/RustCrypto/formats) | 0.6.1 | Apache-2.0 OR MIT | all |
| [phf](https://github.com/rust-phf/rust-phf) | 0.13.1 | MIT | Linux |
| [phf_generator](https://github.com/rust-phf/rust-phf) | 0.13.1 | MIT | Linux |
| [phf_macros](https://github.com/rust-phf/rust-phf) | 0.13.1 | MIT | Linux |
| [phf_shared](https://github.com/rust-phf/rust-phf) | 0.13.1 | MIT | Linux |
| [pico-args](https://github.com/RazrFalcon/pico-args) | 0.5.0 | MIT | all |
| [pin-project](https://github.com/taiki-e/pin-project) | 1.1.13 | Apache-2.0 OR MIT | all |
| [pin-project-internal](https://github.com/taiki-e/pin-project) | 1.1.13 | Apache-2.0 OR MIT | all |
| [pin-project-lite](https://github.com/taiki-e/pin-project-lite) | 0.2.19 | Apache-2.0 OR MIT | all |
| [piper](https://github.com/smol-rs/piper) | 0.2.5 | Apache-2.0 OR MIT | Linux, Windows |
| [pkcs1](https://github.com/RustCrypto/formats) | 0.8.0-rc.4 | Apache-2.0 OR MIT | all |
| [pkcs5](https://github.com/RustCrypto/formats) | 0.8.1 | Apache-2.0 OR MIT | all |
| [pkcs8](https://github.com/RustCrypto/formats) | 0.11.0 | Apache-2.0 OR MIT | all |
| [plotters](https://github.com/plotters-rs/plotters) | 0.3.7 | MIT | all |
| [plotters-backend](https://github.com/plotters-rs/plotters) | 0.3.7 | MIT | all |
| [plotters-svg](https://github.com/plotters-rs/plotters.git) | 0.3.7 | MIT | all |
| [png](https://github.com/image-rs/image-png) | 0.18.1 | Apache-2.0 OR MIT | all |
| [polling](https://github.com/smol-rs/polling) | 3.11.0 | Apache-2.0 OR MIT | all |
| [pollster](https://github.com/zesterer/pollster) | 0.2.5 | Apache-2.0 OR MIT | all |
| [pollster](https://github.com/zesterer/pollster) | 0.4.0 | Apache-2.0 OR MIT | all |
| [poly1305](https://github.com/RustCrypto/universal-hashes) | 0.9.1 | Apache-2.0 OR MIT | all |
| [polycool](https://github.com/linebender/kurbo) | 0.4.0 | Apache-2.0 OR MIT | all |
| [polyval](https://github.com/RustCrypto/universal-hashes) | 0.7.3 | Apache-2.0 OR MIT | all |
| [portable-pty](https://github.com/wezterm/wezterm) | 0.9.0 | MIT | Windows |
| [postage](https://github.com/austinjones/postage-rs) | 0.5.0 | MIT | all |
| [potential_utf](https://github.com/unicode-org/icu4x) | 0.1.5 | Unicode-3.0 | all |
| [ppv-lite86](https://github.com/cryptocorrosion/cryptocorrosion) | 0.2.21 | Apache-2.0 OR MIT | all |
| [presser](https://github.com/EmbarkStudios/presser) | 0.3.1 | Apache-2.0 OR MIT | Linux |
| [primefield](https://github.com/RustCrypto/elliptic-curves) | 0.14.0 | Apache-2.0 OR MIT | all |
| [primeorder](https://github.com/RustCrypto/elliptic-curves) | 0.14.0 | Apache-2.0 OR MIT | all |
| [proc-macro-crate](https://github.com/bkchr/proc-macro-crate) | 3.5.0 | Apache-2.0 OR MIT | all |
| [proc-macro2](https://github.com/dtolnay/proc-macro2) | 1.0.107 | Apache-2.0 OR MIT | all |
| [profiling](https://github.com/aclysma/profiling) | 1.0.18 | Apache-2.0 OR MIT | all |
| [profiling-procmacros](https://github.com/aclysma/profiling) | 1.0.18 | Apache-2.0 OR MIT | all |
| [proptest](https://github.com/proptest-rs/proptest) | 1.12.0 | Apache-2.0 OR MIT | all |
| [proptest-macro](https://github.com/proptest-rs/proptest) | 0.6.0 | Apache-2.0 OR MIT | all |
| [pulp](https://github.com/sarah-quinones/pulp/) | 0.22.3 | MIT | all |
| [pulp-wasm-simd-flag](https://github.com/sarah-quinones/pulp/) | 0.1.1 | MIT | all |
| [pxfm](https://github.com/awxkee/pxfm) | 0.1.30 | Apache-2.0 OR BSD-3-Clause | all |
| [qoi](https://github.com/aldanor/qoi-rust) | 0.4.1 | Apache-2.0 OR MIT | all |
| [quick-error](http://github.com/tailhook/quick-error) | 1.2.3 | Apache-2.0 OR MIT | all |
| [quick-error](http://github.com/tailhook/quick-error) | 2.0.1 | Apache-2.0 OR MIT | all |
| [quick-xml](https://github.com/tafia/quick-xml) | 0.41.0 | MIT | Linux |
| [quote](https://github.com/dtolnay/quote) | 1.0.47 | Apache-2.0 OR MIT | all |
| [rand](https://github.com/rust-random/rand) | 0.10.2 | Apache-2.0 OR MIT | all |
| [rand](https://github.com/rust-random/rand) | 0.8.7 | Apache-2.0 OR MIT | Linux |
| [rand](https://github.com/rust-random/rand) | 0.9.5 | Apache-2.0 OR MIT | all |
| [rand_chacha](https://github.com/rust-random/rand) | 0.3.1 | Apache-2.0 OR MIT | Linux |
| [rand_chacha](https://github.com/rust-random/rand) | 0.9.0 | Apache-2.0 OR MIT | all |
| [rand_core](https://github.com/rust-random/rand_core) | 0.10.1 | Apache-2.0 OR MIT | all |
| [rand_core](https://github.com/rust-random/rand) | 0.6.4 | Apache-2.0 OR MIT | Linux |
| [rand_core](https://github.com/rust-random/rand) | 0.9.5 | Apache-2.0 OR MIT | all |
| [rand_xorshift](https://github.com/rust-random/rngs) | 0.5.0 | Apache-2.0 OR MIT | all |
| [rangemap](https://github.com/jeffparsons/rangemap) | 1.8.0 | Apache-2.0 OR MIT | Linux |
| [rav1e](https://github.com/xiph/rav1e/) | 0.8.1 | BSD-2-Clause | all |
| [ravif](https://github.com/kornelski/cavif-rs) | 0.13.0 | BSD-3-Clause | all |
| [raw-cpuid](https://github.com/gz/rust-cpuid) | 11.6.0 | MIT | all |
| [raw-window-handle](https://github.com/rust-windowing/raw-window-handle) | 0.6.2 | Apache-2.0 OR MIT OR Zlib | all |
| [rayon](https://github.com/rayon-rs/rayon) | 1.12.0 | Apache-2.0 OR MIT | all |
| [rayon-core](https://github.com/rayon-rs/rayon) | 1.13.0 | Apache-2.0 OR MIT | all |
| [read-fonts](https://github.com/googlefonts/fontations) | 0.37.0 | Apache-2.0 OR MIT | Linux |
| [read-fonts](https://github.com/googlefonts/fontations) | 0.41.0 | Apache-2.0 OR MIT | all |
| [reborrow](https://github.com/sarah-ek/reborrow/) | 0.5.5 | MIT | all |
| [ref-cast](https://github.com/dtolnay/ref-cast) | 1.0.26 | Apache-2.0 OR MIT | all |
| [ref-cast-impl](https://github.com/dtolnay/ref-cast) | 1.0.26 | Apache-2.0 OR MIT | all |
| [regex](https://github.com/rust-lang/regex) | 1.13.1 | Apache-2.0 OR MIT | all |
| [regex-automata](https://github.com/rust-lang/regex) | 0.4.16 | Apache-2.0 OR MIT | all |
| [regex-syntax](https://github.com/rust-lang/regex) | 0.8.11 | Apache-2.0 OR MIT | all |
| [renderdoc-sys](https://github.com/ebkalderon/renderdoc-rs) | 1.1.0 | Apache-2.0 OR MIT | Linux |
| [resvg](https://github.com/linebender/resvg) | 0.49.0 | Apache-2.0 OR MIT | all |
| [rfc6979](https://github.com/RustCrypto/signatures) | 0.6.0 | Apache-2.0 OR MIT | all |
| [rgb](https://github.com/kornelski/rust-rgb) | 0.8.53 | MIT | all |
| [ring](https://github.com/briansmith/ring) | 0.17.14 | Apache-2.0 AND ISC | all |
| [ropey](https://github.com/cessen/ropey) | 1.6.1 | MIT | all |
| [roxmltree](https://github.com/RazrFalcon/roxmltree) | 0.20.0 | Apache-2.0 OR MIT | Linux |
| [roxmltree](https://github.com/RazrFalcon/roxmltree) | 0.21.1 | Apache-2.0 OR MIT | all |
| [rsa](https://github.com/RustCrypto/RSA) | 0.10.0-rc.18 | Apache-2.0 OR MIT | all |
| [rugpui](https://github.com/xcomart/rugpui) | 0.1.20 | MIT | all |
| [rugpui-editor](https://github.com/xcomart/rugpui) | 0.1.20 | MIT | all |
| [rugpui-shell](https://github.com/xcomart/rugpui) | 0.1.20 | MIT | all |
| [russh](https://github.com/warp-tech/russh) | 0.65.1 | Apache-2.0 | all |
| [russh-cryptovec](https://github.com/warp-tech/russh) | 0.62.0 | Apache-2.0 | all |
| [russh-sftp](https://github.com/AspectUnk/russh-sftp) | 2.3.0 | Apache-2.0 | all |
| [russh-util](https://github.com/warp-tech/russh) | 0.52.0 | Apache-2.0 | all |
| [rust-i18n](https://github.com/longbridge/rust-i18n) | 4.2.1 | MIT | all |
| [rust-i18n-macro](https://github.com/longbridge/rust-i18n) | 4.2.1 | MIT | all |
| [rust-i18n-support](https://github.com/longbridge/rust-i18n) | 4.2.1 | MIT | all |
| [rustc-demangle](https://github.com/rust-lang/rustc-demangle) | 0.1.28 | Apache-2.0 OR MIT | all |
| [rustc-hash](https://github.com/rust-lang-nursery/rustc-hash) | 1.1.0 | Apache-2.0 OR MIT | Linux |
| [rustc-hash](https://github.com/rust-lang/rustc-hash) | 2.1.3 | Apache-2.0 OR MIT | all |
| [rustix](https://github.com/bytecodealliance/rustix) | 1.1.6 | Apache-2.0 OR Apache-2.0 WITH LLVM-exception OR MIT | Linux, macOS |
| [rustix-openpty](https://github.com/sunfishcode/rustix-openpty) | 0.2.0 | Apache-2.0 OR Apache-2.0 WITH LLVM-exception OR MIT | Linux, macOS |
| [rustls](https://github.com/rustls/rustls) | 0.23.46 | Apache-2.0 OR ISC OR MIT | all |
| [rustls-pki-types](https://github.com/rustls/pki-types) | 1.15.1 | Apache-2.0 OR MIT | all |
| [rustls-webpki](https://github.com/rustls/webpki) | 0.103.16 | ISC | all |
| [rustversion](https://github.com/dtolnay/rustversion) | 1.0.23 | Apache-2.0 OR MIT | all |
| [rusty-fork](https://github.com/altsysrq/rusty-fork) | 0.3.1 | Apache-2.0 OR MIT | all |
| [ryu](https://github.com/dtolnay/ryu) | 1.0.23 | Apache-2.0 OR BSL-1.0 | all |
| [salsa20](https://github.com/RustCrypto/stream-ciphers) | 0.11.0 | Apache-2.0 OR MIT | all |
| [same-file](https://github.com/BurntSushi/same-file) | 1.0.6 | MIT OR Unlicense | all |
| [schemars](https://github.com/GREsau/schemars) | 1.2.1 | MIT | all |
| [schemars_derive](https://github.com/GREsau/schemars) | 1.2.1 | MIT | all |
| [scoped-tls](https://github.com/alexcrichton/scoped-tls) | 1.0.1 | Apache-2.0 OR MIT | Linux |
| [scopeguard](https://github.com/bluss/scopeguard) | 1.2.0 | Apache-2.0 OR MIT | all |
| [scrypt](https://github.com/RustCrypto/password-hashes) | 0.12.0 | Apache-2.0 OR MIT | all |
| [seahash](https://gitlab.redox-os.org/redox-os/seahash) | 4.1.0 | MIT | all |
| [sec1](https://github.com/RustCrypto/formats) | 0.8.1 | Apache-2.0 OR MIT | all |
| [secret-service](https://github.com/hwchen/secret-service-rs.git) | 5.1.0 | Apache-2.0 OR MIT | Linux |
| [security-framework](https://github.com/kornelski/rust-security-framework) | 3.7.0 | Apache-2.0 OR MIT | macOS |
| [security-framework-sys](https://github.com/kornelski/rust-security-framework) | 2.17.0 | Apache-2.0 OR MIT | macOS |
| [self_cell](https://github.com/Voultapher/self_cell) | 1.3.0 | Apache-2.0 OR GPL-2.0-only | Linux |
| [semver](https://github.com/dtolnay/semver) | 1.0.28 | Apache-2.0 OR MIT | macOS |
| [serde](https://github.com/serde-rs/serde) | 1.0.230 | Apache-2.0 OR MIT | all |
| [serde-saphyr](https://github.com/bourumir-wyngs/serde-saphyr) | 0.0.29 | Apache-2.0 OR MIT | all |
| [serde_bytes](https://github.com/serde-rs/bytes) | 0.11.19 | Apache-2.0 OR MIT | all |
| [serde_core](https://github.com/serde-rs/serde) | 1.0.230 | Apache-2.0 OR MIT | all |
| [serde_derive](https://github.com/serde-rs/serde) | 1.0.230 | Apache-2.0 OR MIT | all |
| [serde_derive_internals](https://github.com/serde-rs/serde) | 0.29.1 | Apache-2.0 OR MIT | all |
| [serde_json](https://github.com/serde-rs/json) | 1.0.157 | Apache-2.0 OR MIT | all |
| [serde_norway](https://github.com/cafkafk/serde-yaml) | 0.9.42 | Apache-2.0 OR MIT | all |
| [serde_repr](https://github.com/dtolnay/serde-repr) | 0.1.21 | Apache-2.0 OR MIT | Linux |
| [serde_spanned](https://github.com/toml-rs/toml) | 0.6.9 | Apache-2.0 OR MIT | all |
| [serde_urlencoded](https://github.com/nox/serde_urlencoded) | 0.7.1 | Apache-2.0 OR MIT | all |
| [serdect](https://github.com/RustCrypto/formats) | 0.4.3 | Apache-2.0 OR MIT | all |
| [serial2](https://github.com/de-vri-es/serial2-rs) | 0.2.38 | Apache-2.0 OR BSD-2-Clause | Windows |
| [sha1](https://github.com/RustCrypto/hashes) | 0.11.0 | Apache-2.0 OR MIT | all |
| [sha1_smol](https://github.com/mitsuhiko/sha1-smol) | 1.0.1 | BSD-3-Clause | all |
| [sha2](https://github.com/RustCrypto/hashes) | 0.10.9 | Apache-2.0 OR MIT | Linux |
| [sha2](https://github.com/RustCrypto/hashes) | 0.11.0 | Apache-2.0 OR MIT | all |
| [sha3](https://github.com/RustCrypto/hashes) | 0.11.0 | Apache-2.0 OR MIT | all |
| [sha3](https://github.com/RustCrypto/hashes) | 0.12.0 | Apache-2.0 OR MIT | all |
| [shared_library](https://github.com/tomaka/shared_library/) | 0.1.9 | Apache-2.0 OR MIT | Windows |
| [shell-words](https://github.com/tmiasko/shell-words) | 1.1.1 | Apache-2.0 OR MIT | Windows |
| [signal-hook](https://github.com/vorner/signal-hook) | 0.4.4 | Apache-2.0 OR MIT | Linux, macOS |
| [signal-hook-registry](https://github.com/vorner/signal-hook) | 1.4.8 | Apache-2.0 OR MIT | Linux, macOS |
| [signature](https://github.com/RustCrypto/traits) | 3.0.0 | Apache-2.0 OR MIT | all |
| [simd-adler32](https://github.com/mcountryman/simd-adler32) | 0.3.10 | MIT | all |
| [simd_helpers](https://github.com/lu-zero/simd_helpers) | 0.1.0 | MIT | all |
| [simplecss](https://github.com/linebender/simplecss) | 0.2.2 | Apache-2.0 OR MIT | all |
| [siphasher](https://github.com/jedisct1/rust-siphash) | 1.0.3 | Apache-2.0 OR MIT | all |
| [skrifa](https://github.com/googlefonts/fontations) | 0.40.0 | Apache-2.0 OR MIT | Linux |
| [skrifa](https://github.com/googlefonts/fontations) | 0.44.0 | Apache-2.0 OR MIT | all |
| [slab](https://github.com/tokio-rs/slab) | 0.4.12 | MIT | all |
| [slotmap](https://github.com/orlp/slotmap) | 1.1.1 | Zlib | all |
| [smallvec](https://github.com/servo/rust-smallvec) | 1.15.2 | Apache-2.0 OR MIT | all |
| [smol](https://github.com/smol-rs/smol) | 2.0.2 | Apache-2.0 OR MIT | Linux |
| [smol_str](https://github.com/rust-lang/rust-analyzer/tree/master/lib/smol_str) | 0.3.6 | Apache-2.0 OR MIT | all |
| [socket2](https://github.com/rust-lang/socket2) | 0.6.5 | Apache-2.0 OR MIT | all |
| [spin](https://github.com/mvdnes/spin-rs.git) | 0.10.1 | MIT | all |
| [spin](https://github.com/mvdnes/spin-rs.git) | 0.9.9 | MIT | all |
| [spirv](https://github.com/gfx-rs/rspirv) | 0.4.0+sdk-1.4.341.0 | Apache-2.0 | Linux |
| [spki](https://github.com/RustCrypto/formats) | 0.8.0 | Apache-2.0 OR MIT | all |
| [sponge-cursor](https://github.com/RustCrypto/utils) | 0.1.0 | Apache-2.0 OR MIT | all |
| [ssh-cipher](https://github.com/RustCrypto/SSH) | 0.3.0 | Apache-2.0 OR MIT | all |
| [ssh-encoding](https://github.com/RustCrypto/SSH) | 0.3.0 | Apache-2.0 OR MIT | all |
| [ssh-key](https://github.com/RustCrypto/SSH) | 0.7.0-rc.11 | Apache-2.0 OR MIT | all |
| [stable_deref_trait](https://github.com/storyyeller/stable_deref_trait) | 1.2.1 | Apache-2.0 OR MIT | all |
| [static_assertions](https://github.com/nvzqz/static-assertions-rs) | 1.1.0 | Apache-2.0 OR MIT | all |
| [str_indices](https://github.com/cessen/str_indices) | 0.4.4 | Apache-2.0 OR MIT | all |
| [strict-num](https://github.com/RazrFalcon/strict-num) | 0.1.1 | MIT | all |
| [strum](https://github.com/Peternator7/strum) | 0.28.0 | MIT | all |
| [strum_macros](https://github.com/Peternator7/strum) | 0.28.0 | MIT | all |
| [subtle](https://github.com/dalek-cryptography/subtle) | 2.6.1 | BSD-3-Clause | all |
| [svg_fmt](https://github.com/nical/rust_debug) | 0.4.5 | Apache-2.0 OR MIT | all |
| [svgtypes](https://github.com/linebender/svgtypes) | 0.16.1 | Apache-2.0 OR MIT | all |
| [swash](https://github.com/dfrg/swash) | 0.2.10 | Apache-2.0 OR MIT | Linux |
| [syn](https://github.com/dtolnay/syn) | 2.0.119 | Apache-2.0 OR MIT | all |
| [syn](https://github.com/dtolnay/syn) | 3.0.3 | Apache-2.0 OR MIT | all |
| [synstructure](https://github.com/mystor/synstructure) | 0.13.2 | MIT | all |
| [synstructure](https://github.com/mystor/synstructure) | 0.14.0 | MIT | all |
| [sys-locale](https://github.com/1Password/sys-locale) | 0.3.2 | Apache-2.0 OR MIT | all |
| [sysinfo](https://github.com/GuillaumeGomez/sysinfo) | 0.31.4 | MIT | Linux, Windows |
| [taffy](https://github.com/DioxusLabs/taffy) | 0.16.1 | MIT | all |
| [tempfile](https://github.com/Stebalien/tempfile) | 3.27.0 | Apache-2.0 OR MIT | all |
| [termcolor](https://github.com/BurntSushi/termcolor) | 1.4.1 | MIT OR Unlicense | Linux |
| [thiserror](https://github.com/dtolnay/thiserror) | 1.0.69 | Apache-2.0 OR MIT | all |
| [thiserror](https://github.com/dtolnay/thiserror) | 2.0.19 | Apache-2.0 OR MIT | all |
| [thiserror-impl](https://github.com/dtolnay/thiserror) | 1.0.69 | Apache-2.0 OR MIT | all |
| [thiserror-impl](https://github.com/dtolnay/thiserror) | 2.0.19 | Apache-2.0 OR MIT | all |
| [tiff](https://github.com/image-rs/image-tiff) | 0.11.3 | MIT | all |
| [tiny-keccak](https://crates.io/crates/tiny-keccak) | 2.0.2 | CC0-1.0 | all |
| [tiny-skia](https://github.com/linebender/tiny-skia) | 0.12.0 | BSD-3-Clause | all |
| [tiny-skia-path](https://github.com/linebender/tiny-skia/tree/master/path) | 0.12.0 | BSD-3-Clause | all |
| [tinystr](https://github.com/unicode-org/icu4x) | 0.8.5 | Unicode-3.0 | all |
| [tinytemplate](https://github.com/bheisler/TinyTemplate) | 1.2.1 | Apache-2.0 OR MIT | all |
| [tinyvec](https://github.com/Lokathor/tinyvec) | 1.12.0 | Apache-2.0 OR MIT OR Zlib | all |
| [tinyvec_macros](https://github.com/Soveu/tinyvec_macros) | 0.1.1 | Apache-2.0 OR MIT OR Zlib | all |
| [tokio](https://github.com/tokio-rs/tokio) | 1.53.3 | MIT | all |
| [tokio-macros](https://github.com/tokio-rs/tokio) | 2.7.1 | MIT | all |
| [tokio-util](https://github.com/tokio-rs/tokio) | 0.7.19 | MIT | all |
| [toml](https://github.com/toml-rs/toml) | 0.8.23 | Apache-2.0 OR MIT | all |
| [toml_datetime](https://github.com/toml-rs/toml) | 0.6.11 | Apache-2.0 OR MIT | all |
| [toml_datetime](https://github.com/toml-rs/toml) | 1.1.1+spec-1.1.0 | Apache-2.0 OR MIT | all |
| [toml_edit](https://github.com/toml-rs/toml) | 0.22.27 | Apache-2.0 OR MIT | all |
| [toml_edit](https://github.com/toml-rs/toml) | 0.25.13+spec-1.1.0 | Apache-2.0 OR MIT | all |
| [toml_parser](https://github.com/toml-rs/toml) | 1.1.2+spec-1.1.0 | Apache-2.0 OR MIT | all |
| [toml_write](https://github.com/toml-rs/toml) | 0.1.2 | Apache-2.0 OR MIT | all |
| [tracing](https://github.com/tokio-rs/tracing) | 0.1.44 | MIT | Linux |
| [tracing-attributes](https://github.com/tokio-rs/tracing) | 0.1.31 | MIT | Linux |
| [tracing-core](https://github.com/tokio-rs/tracing) | 0.1.36 | MIT | Linux |
| [triomphe](https://github.com/Manishearth/triomphe) | 0.1.16 | Apache-2.0 OR MIT | all |
| [ttf-parser](https://github.com/harfbuzz/ttf-parser) | 0.25.1 | Apache-2.0 OR MIT | all |
| [typenum](https://github.com/paholg/typenum) | 1.20.1 | Apache-2.0 OR MIT | all |
| [unarray](https://github.com/cameron1024/unarray) | 0.1.4 | Apache-2.0 OR MIT | all |
| [unicode-bidi](https://github.com/servo/unicode-bidi) | 0.3.18 | Apache-2.0 OR MIT | all |
| [unicode-ident](https://github.com/dtolnay/unicode-ident) | 1.0.24 | (MIT OR Apache-2.0) AND Unicode-3.0 | all |
| [unicode-linebreak](https://github.com/axelf4/unicode-linebreak) | 0.1.5 | Apache-2.0 | Linux |
| [unicode-script](https://github.com/unicode-rs/unicode-script) | 0.5.8 | Apache-2.0 OR MIT | all |
| [unicode-segmentation](https://github.com/unicode-rs/unicode-segmentation) | 1.13.3 | Apache-2.0 OR MIT | all |
| [unicode-vo](https://github.com/RazrFalcon/unicode-vo) | 0.1.0 | Apache-2.0 OR MIT | all |
| [unicode-width](https://github.com/unicode-rs/unicode-width) | 0.2.2 | Apache-2.0 OR MIT | all |
| [universal-hash](https://github.com/RustCrypto/traits) | 0.6.1 | Apache-2.0 OR MIT | all |
| [unsafe-libyaml-norway](https://github.com/cafkafk/unsafe-libyaml-norway) | 0.2.15 | MIT | all |
| [untrusted](https://github.com/briansmith/untrusted) | 0.9.0 | ISC | all |
| [ureq](https://github.com/algesten/ureq) | 3.3.0 | Apache-2.0 OR MIT | all |
| [ureq-proto](https://github.com/algesten/ureq-proto) | 0.6.0 | Apache-2.0 OR MIT | all |
| [url](https://github.com/servo/rust-url) | 2.5.9 | Apache-2.0 OR MIT | all |
| [usvg](https://github.com/linebender/resvg) | 0.49.0 | Apache-2.0 OR MIT | all |
| [utf8-zero](https://github.com/algesten/utf8-zero) | 0.8.1 | Apache-2.0 OR MIT | all |
| [utf8_iter](https://github.com/hsivonen/utf8_iter) | 1.0.4 | Apache-2.0 OR MIT | all |
| [utf8parse](https://github.com/alacritty/vte) | 0.2.2 | Apache-2.0 OR MIT | all |
| [uuid](https://github.com/uuid-rs/uuid) | 1.24.0 | Apache-2.0 OR MIT | all |
| [v_frame](https://github.com/rust-av/v_frame) | 0.3.9 | BSD-2-Clause | all |
| [vte](https://github.com/alacritty/vte) | 0.15.0 | Apache-2.0 OR MIT | all |
| [wait-timeout](https://github.com/alexcrichton/wait-timeout) | 0.2.1 | Apache-2.0 OR MIT | all |
| [waker-fn](https://github.com/smol-rs/waker-fn) | 1.2.0 | Apache-2.0 OR MIT | all |
| [walkdir](https://github.com/BurntSushi/walkdir) | 2.5.0 | MIT OR Unlicense | all |
| [wasm-bindgen](https://github.com/wasm-bindgen/wasm-bindgen) | 0.2.129 | Apache-2.0 OR MIT | all |
| [wasm-bindgen-macro](https://github.com/wasm-bindgen/wasm-bindgen/tree/master/crates/macro) | 0.2.129 | Apache-2.0 OR MIT | all |
| [wasm-bindgen-macro-support](https://github.com/wasm-bindgen/wasm-bindgen/tree/main/crates/macro-support) | 0.2.129 | Apache-2.0 OR MIT | all |
| [wasm-bindgen-shared](https://github.com/wasm-bindgen/wasm-bindgen/tree/master/crates/shared) | 0.2.129 | Apache-2.0 OR MIT | all |
| [wayland-backend](https://github.com/smithay/wayland-rs) | 0.3.17 | MIT | Linux |
| [wayland-client](https://github.com/smithay/wayland-rs) | 0.31.15 | MIT | Linux |
| [wayland-cursor](https://github.com/smithay/wayland-rs) | 0.31.14 | MIT | Linux |
| [wayland-protocols](https://github.com/smithay/wayland-rs) | 0.32.13 | MIT | Linux |
| [wayland-protocols-plasma](https://github.com/smithay/wayland-rs) | 0.3.12 | MIT | Linux |
| [wayland-protocols-wlr](https://github.com/smithay/wayland-rs) | 0.3.12 | MIT | Linux |
| [wayland-scanner](https://github.com/smithay/wayland-rs) | 0.31.11 | MIT | Linux |
| [wayland-sys](https://github.com/smithay/wayland-rs) | 0.31.11 | MIT | Linux |
| [web-time](https://github.com/daxpedda/web-time) | 1.1.0 | Apache-2.0 OR MIT | all |
| [webpki-roots](https://github.com/rustls/webpki-roots) | 1.0.10 | CDLA-Permissive-2.0 | all |
| [weezl](https://github.com/image-rs/weezl) | 0.1.12 | Apache-2.0 OR MIT | all |
| [wgpu](https://github.com/gfx-rs/wgpu) | 31.0.1 | Apache-2.0 OR MIT | Linux |
| [wgpu-core](https://github.com/gfx-rs/wgpu) | 31.0.1 | Apache-2.0 OR MIT | Linux |
| [wgpu-core-deps-linux-android-bsd](https://github.com/gfx-rs/wgpu) | 31.0.1 | Apache-2.0 OR MIT | Linux |
| [wgpu-hal](https://github.com/gfx-rs/wgpu) | 31.0.1 | Apache-2.0 OR MIT | Linux |
| [wgpu-naga-bridge](https://github.com/gfx-rs/wgpu) | 31.0.1 | Apache-2.0 OR MIT | Linux |
| [wgpu-sync](https://github.com/gfx-rs/wgpu) | 31.0.1 | Apache-2.0 OR MIT | Linux |
| [wgpu-types](https://github.com/gfx-rs/wgpu) | 31.0.1 | Apache-2.0 OR MIT | Linux |
| [which](https://github.com/harryfei/which-rs.git) | 8.0.6 | MIT | Windows |
| [winapi](https://github.com/retep998/winapi-rs) | 0.3.9 | Apache-2.0 OR MIT | Windows |
| [winapi-util](https://github.com/BurntSushi/winapi-util) | 0.1.11 | MIT OR Unlicense | Windows |
| [windows](https://github.com/microsoft/windows-rs) | 0.57.0 | Apache-2.0 OR MIT | Windows |
| [windows](https://github.com/microsoft/windows-rs) | 0.61.3 | Apache-2.0 OR MIT | Windows |
| [windows](https://github.com/microsoft/windows-rs) | 0.62.2 | Apache-2.0 OR MIT | Windows |
| [windows-capture](https://github.com/NiiightmareXD/windows-capture) | 1.5.0 | MIT | Windows |
| [windows-collections](https://github.com/microsoft/windows-rs) | 0.2.0 | Apache-2.0 OR MIT | Windows |
| [windows-collections](https://github.com/microsoft/windows-rs) | 0.3.2 | Apache-2.0 OR MIT | Windows |
| [windows-core](https://github.com/microsoft/windows-rs) | 0.57.0 | Apache-2.0 OR MIT | Windows |
| [windows-core](https://github.com/microsoft/windows-rs) | 0.61.2 | Apache-2.0 OR MIT | Windows |
| [windows-core](https://github.com/microsoft/windows-rs) | 0.62.2 | Apache-2.0 OR MIT | Windows |
| [windows-future](https://github.com/microsoft/windows-rs) | 0.2.1 | Apache-2.0 OR MIT | Windows |
| [windows-future](https://github.com/microsoft/windows-rs) | 0.3.2 | Apache-2.0 OR MIT | Windows |
| [windows-implement](https://github.com/microsoft/windows-rs) | 0.57.0 | Apache-2.0 OR MIT | Windows |
| [windows-implement](https://github.com/microsoft/windows-rs) | 0.60.2 | Apache-2.0 OR MIT | Windows |
| [windows-interface](https://github.com/microsoft/windows-rs) | 0.57.0 | Apache-2.0 OR MIT | Windows |
| [windows-interface](https://github.com/microsoft/windows-rs) | 0.59.3 | Apache-2.0 OR MIT | Windows |
| [windows-link](https://github.com/microsoft/windows-rs) | 0.1.3 | Apache-2.0 OR MIT | Windows |
| [windows-link](https://github.com/microsoft/windows-rs) | 0.101.0 | Apache-2.0 OR MIT | Windows |
| [windows-link](https://github.com/microsoft/windows-rs) | 0.2.1 | Apache-2.0 OR MIT | Windows |
| [windows-native-keyring-store](https://github.com/open-source-cooperative/windows-native-keyring-store.git) | 1.1.0 | Apache-2.0 OR MIT | Windows |
| [windows-numerics](https://github.com/microsoft/windows-rs) | 0.2.0 | Apache-2.0 OR MIT | Windows |
| [windows-numerics](https://github.com/microsoft/windows-rs) | 0.3.1 | Apache-2.0 OR MIT | Windows |
| [windows-registry](https://github.com/microsoft/windows-rs) | 0.6.1 | Apache-2.0 OR MIT | Windows |
| [windows-result](https://github.com/microsoft/windows-rs) | 0.1.2 | Apache-2.0 OR MIT | Windows |
| [windows-result](https://github.com/microsoft/windows-rs) | 0.3.4 | Apache-2.0 OR MIT | Windows |
| [windows-result](https://github.com/microsoft/windows-rs) | 0.4.1 | Apache-2.0 OR MIT | Windows |
| [windows-strings](https://github.com/microsoft/windows-rs) | 0.4.2 | Apache-2.0 OR MIT | Windows |
| [windows-strings](https://github.com/microsoft/windows-rs) | 0.5.1 | Apache-2.0 OR MIT | Windows |
| [windows-sys](https://github.com/microsoft/windows-rs) | 0.101.0 | Apache-2.0 OR MIT | Windows |
| [windows-sys](https://github.com/microsoft/windows-rs) | 0.52.0 | Apache-2.0 OR MIT | Windows |
| [windows-sys](https://github.com/microsoft/windows-rs) | 0.59.0 | Apache-2.0 OR MIT | Windows |
| [windows-sys](https://github.com/microsoft/windows-rs) | 0.61.2 | Apache-2.0 OR MIT | Windows |
| [windows-targets](https://github.com/microsoft/windows-rs) | 0.52.6 | Apache-2.0 OR MIT | Windows |
| [windows-threading](https://github.com/microsoft/windows-rs) | 0.1.0 | Apache-2.0 OR MIT | Windows |
| [windows-threading](https://github.com/microsoft/windows-rs) | 0.2.1 | Apache-2.0 OR MIT | Windows |
| [windows_aarch64_msvc](https://github.com/microsoft/windows-rs) | 0.52.6 | Apache-2.0 OR MIT | Windows |
| [windows_x86_64_msvc](https://github.com/microsoft/windows-rs) | 0.52.6 | Apache-2.0 OR MIT | Windows |
| [winnow](https://github.com/winnow-rs/winnow) | 0.7.15 | MIT | all |
| [winnow](https://github.com/winnow-rs/winnow) | 1.0.4 | MIT | all |
| [winreg](https://github.com/gentoo90/winreg-rs) | 0.10.1 | MIT | Windows |
| [wnaf](https://github.com/RustCrypto/elliptic-curves) | 0.14.1 | Apache-2.0 OR MIT | all |
| [writeable](https://github.com/unicode-org/icu4x) | 0.6.4 | Unicode-3.0 | all |
| [x11](https://github.com/AltF02/x11-rs.git) | 2.21.0 | MIT | Linux |
| [x11rb](https://github.com/psychon/x11rb) | 0.13.2 | Apache-2.0 OR MIT | Linux |
| [x11rb-protocol](https://github.com/psychon/x11rb) | 0.13.2 | Apache-2.0 OR MIT | Linux |
| [xcb](https://github.com/rust-x-bindings/rust-xcb) | 1.7.0 | MIT | Linux |
| [xcursor](https://github.com/esposm03/xcursor-rs) | 0.3.11 | MIT | Linux |
| [xkbcommon](https://github.com/rust-x-bindings/xkbcommon-rs) | 0.8.0 | MIT | Linux |
| [xkeysym](https://github.com/notgull/xkeysym) | 0.2.1 | Apache-2.0 OR MIT OR Zlib | Linux |
| [xmlwriter](https://github.com/RazrFalcon/xmlwriter) | 0.1.0 | MIT | all |
| [y4m](https://github.com/image-rs/y4m.git) | 0.8.0 | MIT | all |
| [yazi](https://github.com/dfrg/yazi) | 0.2.1 | Apache-2.0 OR MIT | Linux |
| [yeslogic-fontconfig-sys](https://github.com/yeslogic/fontconfig-rs) | 6.0.1 | MIT | Linux |
| [yoke](https://github.com/unicode-org/icu4x) | 0.8.4 | Unicode-3.0 | all |
| [yoke-derive](https://github.com/unicode-org/icu4x) | 0.8.4 | Unicode-3.0 | all |
| [zbus](https://github.com/z-galaxy/zbus/) | 5.19.2 | MIT | Linux |
| [zbus](https://github.com/z-galaxy/zbus/) | 6.10.0 | MIT | Linux |
| [zbus-lockstep](https://github.com/luukvanderduim/zbus-lockstep) | 0.5.2 | MIT | Linux |
| [zbus-lockstep-macros](https://github.com/luukvanderduim/zbus-lockstep) | 0.5.2 | MIT | Linux |
| [zbus-secret-service-keyring-store](https://github.com/open-source-cooperative/zbus-secret-service-keyring-store.git) | 1.0.0 | Apache-2.0 OR MIT | Linux |
| [zbus_macros](https://github.com/z-galaxy/zbus/) | 5.19.2 | MIT | Linux |
| [zbus_macros](https://github.com/z-galaxy/zbus/) | 6.11.1 | MIT | Linux |
| [zbus_names](https://github.com/z-galaxy/zbus/) | 4.3.4 | MIT | Linux |
| [zbus_utils](https://github.com/z-galaxy/zbus/) | 6.2.2 | MIT | Linux |
| [zbus_xml](https://github.com/z-galaxy/zbus/) | 5.2.1 | MIT | Linux |
| [zcheapstr](https://github.com/z-galaxy/zcheapstr/) | 1.4.0 | MIT | Linux |
| [zed-font-kit](https://github.com/servo/font-kit) | 0.3.0 | Apache-2.0 OR MIT | Linux, macOS |
| [zed-scap](https://github.com/helmerapp/scap) | 0.3.0 | MIT | Linux, Windows |
| [zed-xim](https://github.com/Riey/xim-rs) | 0.3.0 | MIT | Linux |
| [zed-xim-ctext](https://github.com/Riey/xim-rs) | 0.3.0 | MIT | Linux |
| [zed-xim-parser](https://github.com/Riey/xim-rs) | 0.3.0 | MIT | Linux |
| [zeno](https://github.com/dfrg/zeno) | 0.3.3 | Apache-2.0 OR MIT | Linux |
| [zerocopy](https://github.com/google/zerocopy) | 0.8.55 | Apache-2.0 OR BSD-2-Clause OR MIT | all |
| [zerocopy-derive](https://github.com/google/zerocopy) | 0.8.55 | Apache-2.0 OR BSD-2-Clause OR MIT | all |
| [zerofrom](https://github.com/unicode-org/icu4x) | 0.1.8 | Unicode-3.0 | all |
| [zerofrom-derive](https://github.com/unicode-org/icu4x) | 0.1.7 | Unicode-3.0 | all |
| [zeroize](https://github.com/RustCrypto/utils) | 1.9.0 | Apache-2.0 OR MIT | all |
| [zeroize_derive](https://github.com/RustCrypto/utils) | 1.5.0 | Apache-2.0 OR MIT | all |
| [zerotrie](https://github.com/unicode-org/icu4x) | 0.2.5 | Unicode-3.0 | all |
| [zerovec](https://github.com/unicode-org/icu4x) | 0.11.9 | Unicode-3.0 | all |
| [zerovec-derive](https://github.com/unicode-org/icu4x) | 0.11.7 | Unicode-3.0 | all |
| [zgvariant](https://github.com/z-galaxy/zgvariant/) | 2.0.0 | MIT | Linux |
| [zgvariant_derive](https://github.com/z-galaxy/zgvariant/) | 2.0.0 | MIT | Linux |
| [zmij](https://github.com/dtolnay/zmij) | 1.0.23 | MIT | all |
| [zocket](https://github.com/z-galaxy/zocket) | 0.2.3 | MIT | Linux |
| [zocket](https://github.com/z-galaxy/zocket) | 0.3.0 | MIT | Linux |
| [zoter](https://github.com/z-galaxy/zoter) | 0.3.1 | MIT | Linux |
| [zruntime](https://github.com/z-galaxy/zruntime) | 0.3.1 | MIT | Linux |
| [zune-core](https://github.com/etemesi254/zune-image) | 0.5.1 | Apache-2.0 OR MIT OR Zlib | all |
| [zune-inflate](https://crates.io/crates/zune-inflate) | 0.2.54 | Apache-2.0 OR MIT OR Zlib | all |
| [zune-jpeg](https://github.com/etemesi254/zune-image/tree/dev/crates/zune-jpeg) | 0.5.15 | Apache-2.0 OR MIT OR Zlib | all |
| [zvariant](https://github.com/z-galaxy/zbus/) | 5.15.2 | MIT | Linux |
| [zvariant_derive](https://github.com/z-galaxy/zbus/) | 5.15.1 | MIT | Linux |
| [zvariant_utils](https://github.com/z-galaxy/zbus/) | 4.2.1 | MIT | Linux |
<!-- third-party-crates:end -->
