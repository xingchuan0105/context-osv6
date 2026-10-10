# Third-Party Notices

_Generated: 2026-09-25 via `scripts/generate-third-party-notices.sh`_

This project (Context OS / AVRag) is licensed under the [MIT License](LICENSE).
Third-party components listed below are subject to their own licenses.

## Commercial deployment checklist

| Priority | Component | License | Action |
|----------|-----------|---------|--------|
| P1 | MinIO (upload / object store) | AGPL-3.0 | Prefer cloud S3/OSS via `S3_*` env vars |
| P1 | Redis **server 7.4+** (Linux SaaS/docker) | RSALv2 / SSPL | Internal cache only; pin ≤7.2 **or** use Valkey. **Not** the desktop Windows pin (see below). |
| P2 | `cssparser` / `selectors` (via `scraper`) | MPL-2.0 | NOTICE; share file changes only if you modify MPL files |
| P2 | `markitdown[all]` transitive extras | varies | Worker image installs Microsoft markitdown (MIT core). Review extras on upgrade; do **not** reintroduce AGPL PDF stacks (e.g. PyMuPDF) without a separate legal review. |

## Runtime infrastructure (not cargo)

| Component | Typical license | Notes |
|-----------|-----------------|-------|
| PostgreSQL | PostgreSQL License | Server DB (SaaS/local) and **desktop bundled** EDB Windows binaries |
| pgvector | PostgreSQL License | Only needed pre-W7 migration; retired with the vector teardown |
| Redis (Linux server) | See checklist | Prefer Valkey or pre-SSPL pin for SaaS |
| Paddle OCR Jobs | API Terms of Service | External SaaS, not open source |
| LLM / Embedding / Search providers | API Terms of Service | DeepSeek, DashScope/SiliconFlow, Brave, etc. |

## Document parsers (worker / avrag-runtime image)

Baked into `avrag-runtime` (see `deploy/docker/avrag-runtime.Dockerfile`). Not Rust crates.

| Component | License | Role | Source |
|-----------|---------|------|--------|
| **markitdown** (Microsoft) | MIT | PDF / text / long-tail convert → markdown | https://github.com/microsoft/markitdown · PyPI `markitdown` |
| **firecrawl-anydoc** | MIT | Office/ODF/RTF/EPUB/CSV → markdown (product non-PDF path) | https://github.com/firecrawl/anydoc · PyPI `firecrawl-anydoc` |
| **anydoc-extract** | MIT (this repo) | Thin CLI wrapper over firecrawl-anydoc for the worker | `avrag-rs/scripts/anydoc-extract/` |

## Desktop client — shell and bundled data-plane

### Shell (Tauri 2)

| Component | License | Notes |
|-----------|---------|-------|
| Tauri 2 + plugins (`desktop/src-tauri`) | MIT OR Apache-2.0 (upstream) | Desktop shell only; product logic is MIT Context OS code |
| WebView2 (Windows) | Microsoft software license | System/runtime dependency of Tauri on Windows |

### Bundled portable runtime (optional NSIS `runtime/`)

Pins: `desktop/runtime/bundled/pins.env`. Stage/pack writes `runtime/THIRD_PARTY.txt` via
`scripts/stage-desktop-bundled-runtime.sh`. End-user setup may embed this tree under `$INSTDIR/runtime/`.

| Component | Version pin (see pins.env) | License | Distribution notes |
|-----------|----------------------------|---------|---------------------|
| PostgreSQL Windows binaries | PG 16.x (EDB zip) | PostgreSQL License | Retain notices under `runtime/pgsql/` |
| pgvector | 0.8.x matching PG 16 | PostgreSQL License | Upstream https://github.com/pgvector/pgvector ; Windows DLL may come from unofficial prebuild (andreiramani `pgvector_pgsql_windows`) — same license family |
| Redis for Windows | **5.0.14.1** (tporadowski port) | **BSD-3-Clause** (historical Redis COPYING) | **Chosen to avoid SSPL/RSALv2**. Do not silently upgrade to Redis 7.4+ Windows builds without license review. Source: https://github.com/tporadowski/redis |

Redis **desktop pin ≠ SaaS Redis**: commercial checklist P1 applies to Linux server Redis 7.4+; the client ships the BSD-era Windows port above.

## Rust dependencies (avrag-rs)

Total crates: **684**

### Apache-2.0 OR MIT (345 crates)

- aead
- aes
- aes-gcm
- ahash
- allocator-api2
- android_system_properties
- anstream
- anstyle
- anstyle-parse
- anstyle-query
- anstyle-wincon
- anyhow
- arbitrary
- arc-swap
- as-any
- async-compression
- async-trait
- atomic-waker
- auto_enums
- autocfg
- base16ct
- base64
- base64ct
- bit-set
- bit-vec
- bitflags
- block-buffer
- blowfish
- bstr
- bumpalo
- bytes-utils
- bzip2
- bzip2-sys
- cast
- cc
- cfg-if
- chacha20
- chrono
- cipher
- clap
- clap_builder
- clap_derive
- clap_lex
- cmake
- cmov
- colorchoice
- compression-codecs
- compression-core
- concurrent-queue
- const-oid
- const-random
- const-random-macro
- core-foundation
- core-foundation-sys
- cpufeatures
- crc
- crc-catalog
- crc-fast
- crc32fast
- crossbeam-deque
- crossbeam-epoch
- crossbeam-queue
- crossbeam-utils
- crypto-bigint
- crypto-common
- ctr
- ctutils
- dary_heap
- der
- deranged
- derive_arbitrary
- derive_utils
- digest
- displaydoc
- dtoa
- dyn-clone
- ecdsa
- either
- elliptic-curve
- email-encoding
- encode_unicode
- equivalent
- errno
- etcetera
- event-listener
- eventsource-stream
- fallible-iterator
- fallible-streaming-iterator
- fastrand
- ff
- filetime
- find-msvc-tools
- flate2
- flume
- fnv
- foreign-types
- foreign-types-shared
- form_urlencoded
- futf
- futures
- futures-channel
- futures-core
- futures-executor
- futures-intrusive
- futures-io
- futures-macro
- futures-sink
- futures-task
- futures-timer
- futures-util
- fxhash
- getopts
- getrandom
- ghash
- glob
- group
- half
- hashbrown
- hashlink
- heck
- hex
- hkdf
- hmac
- home
- html5ever
- http
- httparse
- httpdate
- hybrid-array
- hyper-tls
- iana-time-zone
- iana-time-zone-haiku
- ident_case
- idna
- idna_adapter
- indexmap
- inherent
- inout
- ipnet
- ipnetwork
- is_terminal_polyfill
- itertools
- itoa
- jni
- jni-macros
- jni-sys
- jni-sys-macros
- jobserver
- js-sys
- lazy_static
- lexical-core
- lexical-parse-float
- lexical-parse-integer
- lexical-util
- lexical-write-float
- lexical-write-integer
- libc
- lock_api
- log
- lzma-sys
- mac
- markup5ever
- match_token
- md-5
- mime
- minimal-lexical
- native-tls
- no_std_io2
- num-bigint
- num-bigint-dig
- num-complex
- num-conv
- num-integer
- num-iter
- num-traits
- once_cell
- once_cell_polyfill
- opaque-debug
- openssl-macros
- openssl-probe
- p256
- parking
- parking_lot
- parking_lot_core
- pbkdf2
- pem-rfc7468
- percent-encoding
- pin-project
- pin-project-internal
- pin-project-lite
- pin-utils
- pkcs1
- pkcs8
- pkg-config
- plain
- polyval
- powerfmt
- ppv-lite86
- primeorder
- proc-macro-error-attr2
- proc-macro-error2
- proc-macro2
- prometheus-client
- prometheus-client-derive-encode
- proptest
- quick-error
- quinn
- quinn-proto
- quinn-udp
- quote
- rand
- rand_chacha
- rand_core
- rand_pcg
- rand_xorshift
- rayon
- rayon-core
- ref-cast
- ref-cast-impl
- regex
- regex-automata
- regex-lite
- regex-syntax
- reqwest
- rfc6979
- rle-decode-fast
- rsa
- rustc-hash
- rustc_version
- rustls-pki-types
- rustls-platform-verifier
- rustls-platform-verifier-android
- rustversion
- rusty-fork
- scopeguard
- sea-query
- sea-query-derive
- sec1
- security-framework
- security-framework-sys
- semver
- serde
- serde_core
- serde_derive
- serde_derive_internals
- serde_json
- serde_path_to_error
- serde_urlencoded
- serde_yaml
- servo_arc
- sha1
- sha2
- shlex
- signal-hook-registry
- signature
- simd_cesu8
- simdutf8
- siphasher
- smallvec
- socket2
- spki
- sqlx
- sqlx-core
- sqlx-macros
- sqlx-macros-core
- sqlx-mysql
- sqlx-postgres
- sqlx-sqlite
- stable_deref_trait
- streaming-iterator
- string_cache
- string_cache_codegen
- stringprep
- syn
- system-configuration
- system-configuration-sys
- tar
- tempfile
- tendril
- thiserror
- thiserror-impl
- thread_local
- time
- time-core
- time-macros
- tokio-rustls
- tungstenite
- typenum
- unarray
- unicase
- unicode-bidi
- unicode-normalization
- unicode-properties
- unicode-segmentation
- unicode-width
- universal-hash
- ureq
- ureq-proto
- url
- utf-8
- utf8-zero
- utf8_iter
- utf8parse
- utoipa
- utoipa-gen
- utoipa-swagger-ui
- uuid
- vcpkg
- version_check
- wait-timeout
- wasm-bindgen
- wasm-bindgen-futures
- wasm-bindgen-macro
- wasm-bindgen-macro-support
- wasm-bindgen-shared
- wasm-streams
- web-sys
- web-time
- winapi
- winapi-i686-pc-windows-gnu
- winapi-x86_64-pc-windows-gnu
- windows-core
- windows-implement
- windows-interface
- windows-link
- windows-registry
- windows-result
- windows-strings
- windows-sys
- windows-targets
- windows_aarch64_gnullvm
- windows_aarch64_msvc
- windows_i686_gnu
- windows_i686_gnullvm
- windows_i686_msvc
- windows_x86_64_gnu
- windows_x86_64_gnullvm
- windows_x86_64_msvc
- xattr
- xmlparser
- xz2
- zeroize
- zeroize_derive
- zstd-safe
- zstd-sys

### MIT (161 crates)

- agent-loop
- agent-tools
- analytics
- any_spawner
- app
- app-admin
- app-billing
- app-bootstrap
- app-chat
- app-core
- app-documents
- async-stream
- async-stream-impl
- atoi
- context-os-api
- avrag-billing
- avrag-cache-redis
- avrag-chatmemory
- avrag-code-interpreter
- avrag-duckdb-store
- avrag-guardrails
- avrag-llm
- context-os-migrate
- avrag-rag-core
- avrag-rag-core-ports
- avrag-retrieval-data-plane
- avrag-search
- avrag-share
- avrag-storage-pg
- avrag-storage-pgvector
- context-os-worker
- axum
- axum-core
- axum-extra
- axum-macros
- base64-simd
- bcrypt
- bytes
- cfg_aliases
- combine
- comfy-table
- common
- console
- context-os
- contracts
- core_maths
- crossterm
- crossterm_winapi
- crunchy
- darling
- darling_core
- darling_macro
- data-encoding
- deflate64
- derive_more
- dotenvy
- duckdb
- e2e-analyzer
- email_address
- evalexpr
- evidence-form
- fancy-regex
- fs_extra
- generic-array
- h2
- headers
- headers-core
- heavytail
- http-body
- http-body-util
- hyper
- hyper-util
- ingestion
- ingestion-types
- jieba-macros
- jieba-rs
- jsonwebtoken
- lettre
- libduckdb-sys
- libflate
- libflate_lz77
- libm
- libredox
- libsqlite3-sys
- lru
- lzma-rs
- matchers
- mime_guess
- mio
- multer
- nanoid
- new_debug_unreachable
- nom
- nu-ansi-term
- openssl-sys
- ordered-float
- outref
- pem
- phf
- phf_codegen
- phf_generator
- phf_macros
- phf_shared
- precomputed-hash
- pulldown-cmark
- rag_quality
- redox_syscall
- rig-core
- rust-embed
- rust-embed-impl
- rust-embed-utils
- schannel
- schemars
- schemars_derive
- sharded-slab
- simd-adler32
- slab
- spin
- storage-local
- strsim
- strum
- strum_macros
- synstructure
- telemetry
- text-splitter
- tiktoken-rs
- tokio
- tokio-macros
- tokio-native-tls
- tokio-stream
- tokio-tungstenite
- tokio-util
- tower
- tower-http
- tower-layer
- tower-service
- tracing
- tracing-attributes
- tracing-core
- tracing-futures
- tracing-log
- tracing-subscriber
- transport-http
- tree-sitter
- tree-sitter-go
- tree-sitter-java
- tree-sitter-javascript
- tree-sitter-language
- tree-sitter-python
- tree-sitter-rust
- tree-sitter-typescript
- try-lock
- unsafe-libyaml
- urlencoding
- valuable
- vsimd
- want
- write-core
- zip
- zmij
- zstd

### Apache-2.0 (42 crates)

- arrow
- arrow-arith
- arrow-buffer
- arrow-cast
- arrow-data
- arrow-ord
- arrow-row
- arrow-schema
- arrow-select
- arrow-string
- aws-config
- aws-credential-types
- aws-runtime
- aws-sdk-s3
- aws-sdk-sso
- aws-sdk-ssooidc
- aws-sdk-sts
- aws-sigv4
- aws-smithy-async
- aws-smithy-checksums
- aws-smithy-eventstream
- aws-smithy-http
- aws-smithy-http-client
- aws-smithy-json
- aws-smithy-observability
- aws-smithy-query
- aws-smithy-runtime
- aws-smithy-runtime-api
- aws-smithy-runtime-api-macros
- aws-smithy-schema
- aws-smithy-types
- aws-smithy-xml
- aws-types
- backon
- include-flate
- include-flate-codegen
- include-flate-compress
- insta
- openssl
- similar
- sync_wrapper
- zopfli

### Unicode-3.0 (22 crates)

- icu_collections
- icu_locale
- icu_locale_core
- icu_locale_data
- icu_normalizer
- icu_normalizer_data
- icu_properties
- icu_properties_data
- icu_provider
- icu_segmenter
- icu_segmenter_data
- litemap
- potential_utf
- tinystr
- writeable
- yoke
- yoke-derive
- zerofrom
- zerofrom-derive
- zerotrie
- zerovec
- zerovec-derive

### MIT OR Unlicense (8 crates)

- aho-corasick
- byteorder
- csv
- csv-core
- memchr
- same-file
- walkdir
- winapi-util

### Apache-2.0 OR Apache-2.0 WITH LLVM-exception OR MIT (5 crates)

- linux-raw-sys
- rustix
- wasi
- wasip2
- wit-bindgen

### ISC (6 crates)

- ego-tree
- maxminddb
- rustls-webpki
- scraper
- simple_asn1
- untrusted

### Apache-2.0 OR ISC OR MIT (4 crates)

- hyper-rustls
- rustls
- rustls-native-certs
- sct

### Apache-2.0 OR MIT OR Zlib (4 crates)

- lru-slab
- miniz_oxide
- tinyvec
- tinyvec_macros

### MPL-2.0 (4 crates)

- cssparser
- cssparser-macros
- dtoa-short
- selectors

### Zlib (3 crates)

- adler32
- foldhash
- zlib-rs

### BSD-3-Clause (3 crates)

- redis
- sha1_smol
- subtle

### CDLA-Permissive-2.0 (2 crates)

- webpki-root-certs
- webpki-roots

### Apache-2.0 OR BSD-2-Clause OR MIT (2 crates)

- zerocopy
- zerocopy-derive

### Apache-2.0 OR BSL-1.0 OR MIT (2 crates)

- wasite
- whoami

### Apache-2.0 OR CC0-1.0 OR MIT-0 (2 crates)

- constant_time_eq
- dunce

### Apache-2.0 OR LGPL-2.1-or-later OR MIT (1 crates)

- r-efi

### (Apache-2.0 OR ISC OR MIT) AND (Apache-2.0 OR ISC OR MIT-0) AND (Apache-2.0 OR ISC) AND Apache-2.0 AND BSD-3-Clause AND ISC AND MIT (1 crates)

- aws-lc-sys

### (Apache-2.0 OR ISC) AND ISC (1 crates)

- aws-lc-rs

### (Apache-2.0 OR MIT) AND BSD-3-Clause (1 crates)

- encoding_rs

### (Apache-2.0 OR MIT) AND Unicode-3.0 (1 crates)

- unicode-ident

### 0BSD (1 crates)

- quoted_printable

### 0BSD OR Apache-2.0 OR MIT (1 crates)

- adler2

### Apache-2.0 AND ISC (1 crates)

- ring

### Apache-2.0 AND MIT (1 crates)

- arrow-array

### Apache-2.0 OR BSL-1.0 (1 crates)

- ryu

### BSD-2-Clause (1 crates)

- cedarwood

### BSD-3-Clause AND MIT (1 crates)

- matchit

### CC0-1.0 (1 crates)

- tiny-keccak

## Rust dependencies (frontend_rust)

Total crates: **273**

### Apache-2.0 OR MIT (146 crates)

- android_system_properties
- anyhow
- async-lock
- async-once-cell
- async-trait
- atomic-waker
- attribute-derive
- autocfg
- base64
- bitflags
- block-buffer
- bumpalo
- camino
- cc
- cfg-if
- chrono
- codee
- config
- console_error_panic_hook
- core-foundation-sys
- cpufeatures
- crc32fast
- crypto-common
- derive-where
- digest
- displaydoc
- drain_filter_polyfill
- either
- equivalent
- event-listener
- event-listener-strategy
- find-msvc-tools
- flate2
- form_urlencoded
- futures
- futures-channel
- futures-core
- futures-executor
- futures-io
- futures-macro
- futures-sink
- futures-task
- futures-util
- getrandom
- gloo-net
- gloo-utils
- guardian
- hashbrown
- http
- httparse
- httpdate
- iana-time-zone
- iana-time-zone-haiku
- idna
- idna_adapter
- indexmap
- interpolator
- inventory
- itertools
- itoa
- js-sys
- libc
- log
- manyhow
- manyhow-macros
- mime
- num-traits
- once_cell
- parking
- paste
- pathdiff
- percent-encoding
- pin-project
- pin-project-internal
- pin-project-lite
- ppv-lite86
- prettyplease
- proc-macro-error-attr2
- proc-macro-error2
- proc-macro-utils
- proc-macro2
- proc-macro2-diagnostics
- quote
- rand
- rand_chacha
- rand_core
- regex
- regex-automata
- regex-lite
- regex-syntax
- rustc-hash
- rustc_version
- rustversion
- semver
- send_wrapper
- serde
- serde_core
- serde_derive
- serde_json
- serde_path_to_error
- serde_qs
- serde_spanned
- serde_urlencoded
- sha1
- sha2
- shlex
- smallvec
- socket2
- stable_deref_trait
- syn
- syn_derive
- thiserror
- thiserror-impl
- toml
- toml_datetime
- toml_parser
- tungstenite
- typed-builder
- typed-builder-macro
- typenum
- unicase
- unicode-segmentation
- unicode-xid
- url
- utf8_iter
- utoipa
- utoipa-gen
- uuid
- version_check
- wasm-bindgen
- wasm-bindgen-futures
- wasm-bindgen-macro
- wasm-bindgen-macro-support
- wasm-bindgen-shared
- wasm-streams
- wasm_split_helpers
- wasm_split_macros
- web-sys
- windows-core
- windows-implement
- windows-interface
- windows-link
- windows-result
- windows-strings
- windows-sys
- yansi

### MIT (73 crates)

- any_spawner
- async-stream
- async-stream-impl
- attribute-derive-macro
- axum
- axum-core
- bytes
- collection_literals
- const-str
- const_str_slice_concat
- contracts
- convert_case
- convert_case_extras
- data-encoding
- either_of
- erased
- generic-array
- html-escape
- http-body
- http-body-util
- http-range-header
- hydration_context
- hyper
- hyper-util
- leptos
- leptos_axum
- leptos_config
- leptos_dom
- leptos_hot_reload
- leptos_integration_utils
- leptos_macro
- leptos_meta
- leptos_router
- leptos_router_macro
- leptos_server
- mime_guess
- mio
- multer
- next_tuple
- oco_ref
- or_poisoned
- pulldown-cmark
- pulldown-cmark-escape
- quote-use
- quote-use-macros
- reactive_graph
- reactive_stores
- reactive_stores_macro
- rstml
- server_fn
- server_fn_macro
- server_fn_macro_default
- simd-adler32
- slab
- spin
- synstructure
- tachys
- throw_error
- tokio
- tokio-macros
- tokio-tungstenite
- tokio-util
- tower
- tower-http
- tower-layer
- tower-service
- tracing
- tracing-core
- web-sdk
- web-server
- web-ui
- winnow
- zmij

### Unicode-3.0 (18 crates)

- icu_collections
- icu_locale_core
- icu_normalizer
- icu_normalizer_data
- icu_properties
- icu_properties_data
- icu_provider
- litemap
- potential_utf
- tinystr
- writeable
- yoke
- yoke-derive
- zerofrom
- zerofrom-derive
- zerotrie
- zerovec
- zerovec-derive

### Zlib (6 crates)

- const_format
- const_format_proc_macros
- konst
- konst_macro_rules
- slotmap
- zlib-rs

### MIT OR Unlicense (5 crates)

- aho-corasick
- memchr
- same-file
- walkdir
- winapi-util

### Apache-2.0 OR Apache-2.0 WITH LLVM-exception OR MIT (3 crates)

- wasi
- wasip2
- wit-bindgen

### Apache-2.0 OR BSD-2-Clause OR MIT (2 crates)

- zerocopy
- zerocopy-derive

### Apache-2.0 OR LGPL-2.1-or-later OR MIT (1 crates)

- r-efi

### BSD-3-Clause (2 crates)

- alloc-no-stdlib
- alloc-stdlib

### BSD-3-Clause AND MIT (2 crates)

- brotli
- matchit

### (Apache-2.0 OR MIT) AND BSD-3-Clause (1 crates)

- encoding_rs

### (Apache-2.0 OR MIT) AND Unicode-3.0 (1 crates)

- unicode-ident

### 0BSD OR Apache-2.0 OR MIT (1 crates)

- adler2

### Apache-2.0 (1 crates)

- sync_wrapper

### Apache-2.0 OR BSL-1.0 (1 crates)

- ryu

### Apache-2.0 OR MIT OR Zlib (1 crates)

- miniz_oxide

### BSD-3-Clause OR MIT (1 crates)

- brotli-decompressor

### BSL-1.0 (1 crates)

- xxhash-rust

### CC0-1.0 (1 crates)

- base16

## Regeneration

```bash
./scripts/generate-third-party-notices.sh
./scripts/check-licenses.sh
```
