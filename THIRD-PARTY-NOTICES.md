# Third-party notices

<!-- Written by tools/notices/notices.py. Do not edit: run `python3 tools/notices/notices.py`. -->

Stellarator 0.5.0 includes code and data that others wrote. This file lists them with their licenses: the Rust packages (crates) compiled into each thing Stellarator ships, the Rust standard library, and the other files that ship (fonts, icons, JavaScript, parts of the installers). Stellarator itself is under the MIT license (`LICENSE`).

The desktop app shows this file in Settings > About > Licenses, and the web UI does the same. `stellarator-server notices` prints it. The Docker image has it at `/usr/share/doc/stellarator/THIRD-PARTY-NOTICES.md`; the installers put it next to the app (docs/desktop.md, "Third-party notices").

## How this file is made

- `tools/notices/notices.py` writes it from `Cargo.lock`, `app/Cargo.lock` and the files it names; CI fails when it is out of date. After a dependency change, run `python3 tools/notices/notices.py` and commit the result.
- The Cargo packages of each build below are those `cargo tree --edges normal,no-proc-macro --target <target>` lists. Build dependencies and procedural macros run only while the code compiles: they do not end up in a binary and are not listed. Stellarator's own crates are not listed.
- The desktop app's executable is the runner `nsh package` builds around `app/` (nsh 0.6.1). `app/packaging/runner` declares the same dependencies, so `app/Cargo.lock` pins them; the packaging jobs check that the runner nsh built links the same crates.
- For each package: the license in its `Cargo.toml`, its authors, the copyright lines found in its license and notice files, and its license texts. The texts are every LICENSE, LICENCE, COPYING, NOTICE and COPYRIGHT file in the package, including those of the C code some packages bundle (QuickJS in `rquickjs-sys`, AWS-LC in `aws-lc-sys`, Oniguruma in `onig_sys`, zstd in `zstd-sys`, BoringSSL-derived code in `ring`), SQLite's notice from `libsqlite3-sys`, and the licenses of the syntax definitions `two-face` embeds. Files in tests, examples and benchmarks are not read; "Files left out" lists the others that are not.
- Each license text is printed once, under "License texts", with the packages that use it. A text that several files share is printed without its copyright lines; those lines are listed with each package. Apache-2.0 NOTICE files are printed whole.
- A package that ships no text of its license gets the license files of its repository at the commit it was published from, where they exist (kept in `tools/notices/vendor/crates`), and otherwise the standard text of that license. The copyright holder printed with a standard text comes from the package's license files, else from its source files' headers, else from its authors, else its repository; none for a license that asks for no notice (CC0-1.0, Unlicense, MIT-0, 0BSD). "Standard and supplied texts" lists those packages and says which.
- Each Cargo package's source is at `https://crates.io/crates/<name>/<version>`.
- The AppImage starts with the AppImage runtime, pinned to one release of type2-runtime; "Other third-party material" lists it and the libraries it links, which were read from its build files and its binary. Each release carries the source of the runtime and of libfuse beside the AppImage (Stellarator_<version>_AppImage-runtime-source.tar.gz).
- The Docker image is built on `debian:bookworm-slim`. The Debian packages in it keep their own notices in `/usr/share/doc/<package>/copyright`.

## What ships

| Artifact | Binary | Cargo packages it is built from | Target | Third-party Cargo packages |
| --- | --- | --- | --- | --- |
| Docker image (amd64) | the two binaries in the image | `stellarator-server`, `stellarator-mock` | `x86_64-unknown-linux-gnu` | 252 |
| Docker image (arm64) | the two binaries in the image | `stellarator-server`, `stellarator-mock` | `aarch64-unknown-linux-gnu` | 251 |
| macOS app (Apple Silicon) | the app's executable in the `.dmg` | `stellarator-runner` | `aarch64-apple-darwin` | 425 |
| macOS app (Intel) | the app's executable in the `.dmg` | `stellarator-runner` | `x86_64-apple-darwin` | 426 |
| Windows app | the app's executable in the `-setup.exe` and the `.msi` | `stellarator-runner` | `x86_64-pc-windows-msvc` | 434 |
| Linux app | the app's executable in the `.deb` and the AppImage | `stellarator-runner` | `x86_64-unknown-linux-gnu` | 463 |
| web UI | the WebAssembly module the server serves | `stellarator-runner` | `wasm32-unknown-unknown` | 146 |

The server in the Docker image embeds the web UI (the WebAssembly module and the files of the web package), so the web UI's packages and files are in the image too.

519 Cargo packages in all, and 18 other items.

## Packages

### adler2 2.0.1

- License: 0BSD OR MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Authors: Jonas Schievink \<jonasschievink@gmail.com\>, oyvindln \<oyvindln@users.noreply.github.com\>
- Copyright:
  - Copyright (C) Jonas Schievink \<jonasschievink@gmail.com\>
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 22](#text-22-bsd-zero-clause-license) (`LICENSE-0BSD`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### ahash 0.8.12

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Tom Kaitchuck \<Tom.Kaitchuck@gmail.com\>
- Copyright:
  - Copyright (c) 2018 Tom Kaitchuck
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### aho-corasick 1.1.5

- License: Unlicense OR MIT
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Authors: Andrew Gallant \<jamslam@gmail.com\>
- Copyright:
  - Copyright (c) 2015 Andrew Gallant
- Texts: [Text 25](#text-25-copying-of-aho-corasick) (`COPYING`), [Text 64](#text-64-mit-license) (`LICENSE-MIT`), [Text 108](#text-108-the-unlicense) (`UNLICENSE`)

### alloc-no-stdlib 2.0.4

- License: BSD-3-Clause
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Daniel Reiter Horn \<danielrh@dropbox.com\>
- Copyright:
  - Copyright (c) 2016 Dropbox, Inc.
- Texts: [Text 13](#text-13-bsd-3-clause-license) (`LICENSE`)

### alloc-no-stdlib 3.0.0

- License: BSD-3-Clause
- Ships in: macOS app, Windows app, Linux app, web UI
- Authors: Daniel Reiter Horn \<danielrh@dropbox.com\>
- Copyright:
  - Copyright (c) 2016 Dropbox, Inc.
- Texts: [Text 13](#text-13-bsd-3-clause-license) (`LICENSE`)

### alloc-stdlib 0.2.4

- License: BSD-3-Clause
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Daniel Reiter Horn \<danielrh@dropbox.com\>
- Copyright:
  - Copyright (c) 2016 Dropbox, Inc.
- Texts: [Text 13](#text-13-bsd-3-clause-license) (`LICENSE`)

### allocator-api2 0.2.21

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Zakarum \<zaq.dev@icloud.com\>
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### ambient-authority 0.0.2

- License: Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Dan Gohman \<dev@sunfishcode.online\>
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 1](#text-1-apache-license-20) (`LICENSE-Apache-2.0_WITH_LLVM-exception`), [Text 29](#text-29-copyright-of-ambient-authority) (`COPYRIGHT`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### anstream 1.0.0

- License: MIT OR Apache-2.0
- Ships in: macOS app, Windows app, Linux app
- Copyright:
  - Copyright (c) Individual contributors
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### anstyle 1.0.14

- License: MIT OR Apache-2.0
- Ships in: macOS app, Windows app, Linux app
- Copyright:
  - Copyright (c) Individual contributors
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### anstyle-parse 1.0.0

- License: MIT OR Apache-2.0
- Ships in: macOS app, Windows app, Linux app
- Copyright:
  - Copyright (c) Individual contributors
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### anstyle-query 1.1.5

- License: MIT OR Apache-2.0
- Ships in: macOS app, Windows app, Linux app
- Copyright:
  - Copyright (c) Individual contributors
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### anstyle-wincon 3.0.11

- License: MIT OR Apache-2.0
- Ships in: Windows app
- Copyright:
  - Copyright (c) Individual contributors
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### anyhow 1.0.104

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Authors: David Tolnay \<dtolnay@gmail.com\>
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### arc-swap 1.9.5

- License: MIT OR Apache-2.0
- Ships in: macOS app, Windows app, Linux app, web UI
- Authors: Michal 'vorner' Vaner \<vorner@vorner.cz\>
- Copyright:
  - Copyright (c) 2017 arc-swap developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### arrayref 0.3.9

- License: BSD-2-Clause
- Ships in: macOS app, Windows app, Linux app
- Authors: David Roundy \<roundyd@physics.oregonstate.edu\>
- Copyright:
  - Copyright (c) 2015 David Roundy \<roundyd@physics.oregonstate.edu\>
- Texts: [Text 5](#text-5-bsd-2-clause-license) (`LICENSE`)

### arrayvec 0.7.8

- License: MIT OR Apache-2.0
- Ships in: macOS app, Windows app, Linux app, web UI
- Authors: bluss
- Copyright:
  - Copyright (c) Ulrik Sverdrup "bluss" 2015-2023
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### arrow-array 54.3.1

- License: Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Apache Arrow \<dev@arrow.apache.org\>
- Copyright:
  - Copyright 2016-2019 The Apache Software Foundation
  - Copyright (C) 2015 Dato, Inc.
  - Copyright (c) 2009 Carnegie Mellon University.
  - Copyright (c) 2009 Google Inc. All rights reserved.
  - Copyright https://code.google.com/p/mman-win32/
  - Copyright (c) 2011 The LevelDB Authors. All rights reserved.
  - Copyright 2001-2009 Kitware, Inc.
  - Copyright 2012-2014 Continuum Analytics, Inc.
  - Copyright (c) 2013-2016, Matt Terry and Matthew Brett; all rights reserved.
  - Copyright (c) 2015 Cloudera, Inc.
  - Copyright (C) 2017-2018 Dremio Corporation
  - Copyright (C) 2007 The Guava Authors
  - Copyright 2000-2019 Kitware, Inc. and Contributors
  - Copyright 2016 The Apache Software Foundation
  - Copyright 2013-2019 The Apache Software Foundation
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE.txt`), [Text 90](#text-90-notice-of-arrow-array) (`NOTICE.txt`)

### arrow-buffer 54.3.1

- License: Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Apache Arrow \<dev@arrow.apache.org\>
- Copyright:
  - Copyright 2016-2019 The Apache Software Foundation
  - Copyright (C) 2015 Dato, Inc.
  - Copyright (c) 2009 Carnegie Mellon University.
  - Copyright (c) 2009 Google Inc. All rights reserved.
  - Copyright https://code.google.com/p/mman-win32/
  - Copyright (c) 2011 The LevelDB Authors. All rights reserved.
  - Copyright 2001-2009 Kitware, Inc.
  - Copyright 2012-2014 Continuum Analytics, Inc.
  - Copyright (c) 2013-2016, Matt Terry and Matthew Brett; all rights reserved.
  - Copyright (c) 2015 Cloudera, Inc.
  - Copyright (C) 2017-2018 Dremio Corporation
  - Copyright (C) 2007 The Guava Authors
  - Copyright 2000-2019 Kitware, Inc. and Contributors
  - Copyright 2016 The Apache Software Foundation
  - Copyright 2013-2019 The Apache Software Foundation
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE.txt`), [Text 90](#text-90-notice-of-arrow-array) (`NOTICE.txt`)

### arrow-cast 54.3.1

- License: Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Apache Arrow \<dev@arrow.apache.org\>
- Copyright:
  - Copyright 2016-2019 The Apache Software Foundation
  - Copyright (C) 2015 Dato, Inc.
  - Copyright (c) 2009 Carnegie Mellon University.
  - Copyright (c) 2009 Google Inc. All rights reserved.
  - Copyright https://code.google.com/p/mman-win32/
  - Copyright (c) 2011 The LevelDB Authors. All rights reserved.
  - Copyright 2001-2009 Kitware, Inc.
  - Copyright 2012-2014 Continuum Analytics, Inc.
  - Copyright (c) 2013-2016, Matt Terry and Matthew Brett; all rights reserved.
  - Copyright (c) 2015 Cloudera, Inc.
  - Copyright (C) 2017-2018 Dremio Corporation
  - Copyright (C) 2007 The Guava Authors
  - Copyright 2000-2019 Kitware, Inc. and Contributors
  - Copyright 2016 The Apache Software Foundation
  - Copyright 2013-2019 The Apache Software Foundation
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE.txt`), [Text 90](#text-90-notice-of-arrow-array) (`NOTICE.txt`)

### arrow-data 54.3.1

- License: Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Apache Arrow \<dev@arrow.apache.org\>
- Copyright:
  - Copyright 2016-2019 The Apache Software Foundation
  - Copyright (C) 2015 Dato, Inc.
  - Copyright (c) 2009 Carnegie Mellon University.
  - Copyright (c) 2009 Google Inc. All rights reserved.
  - Copyright https://code.google.com/p/mman-win32/
  - Copyright (c) 2011 The LevelDB Authors. All rights reserved.
  - Copyright 2001-2009 Kitware, Inc.
  - Copyright 2012-2014 Continuum Analytics, Inc.
  - Copyright (c) 2013-2016, Matt Terry and Matthew Brett; all rights reserved.
  - Copyright (c) 2015 Cloudera, Inc.
  - Copyright (C) 2017-2018 Dremio Corporation
  - Copyright (C) 2007 The Guava Authors
  - Copyright 2000-2019 Kitware, Inc. and Contributors
  - Copyright 2016 The Apache Software Foundation
  - Copyright 2013-2019 The Apache Software Foundation
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE.txt`), [Text 90](#text-90-notice-of-arrow-array) (`NOTICE.txt`)

### arrow-ipc 54.3.1

- License: Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Apache Arrow \<dev@arrow.apache.org\>
- Copyright:
  - Copyright 2016-2019 The Apache Software Foundation
  - Copyright (C) 2015 Dato, Inc.
  - Copyright (c) 2009 Carnegie Mellon University.
  - Copyright (c) 2009 Google Inc. All rights reserved.
  - Copyright https://code.google.com/p/mman-win32/
  - Copyright (c) 2011 The LevelDB Authors. All rights reserved.
  - Copyright 2001-2009 Kitware, Inc.
  - Copyright 2012-2014 Continuum Analytics, Inc.
  - Copyright (c) 2013-2016, Matt Terry and Matthew Brett; all rights reserved.
  - Copyright (c) 2015 Cloudera, Inc.
  - Copyright (C) 2017-2018 Dremio Corporation
  - Copyright (C) 2007 The Guava Authors
  - Copyright 2000-2019 Kitware, Inc. and Contributors
  - Copyright 2016 The Apache Software Foundation
  - Copyright 2013-2019 The Apache Software Foundation
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE.txt`), [Text 90](#text-90-notice-of-arrow-array) (`NOTICE.txt`)

### arrow-json 54.3.1

- License: Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Apache Arrow \<dev@arrow.apache.org\>
- Copyright:
  - Copyright 2016-2019 The Apache Software Foundation
  - Copyright (C) 2015 Dato, Inc.
  - Copyright (c) 2009 Carnegie Mellon University.
  - Copyright (c) 2009 Google Inc. All rights reserved.
  - Copyright https://code.google.com/p/mman-win32/
  - Copyright (c) 2011 The LevelDB Authors. All rights reserved.
  - Copyright 2001-2009 Kitware, Inc.
  - Copyright 2012-2014 Continuum Analytics, Inc.
  - Copyright (c) 2013-2016, Matt Terry and Matthew Brett; all rights reserved.
  - Copyright (c) 2015 Cloudera, Inc.
  - Copyright (C) 2017-2018 Dremio Corporation
  - Copyright (C) 2007 The Guava Authors
  - Copyright 2000-2019 Kitware, Inc. and Contributors
  - Copyright 2016 The Apache Software Foundation
  - Copyright 2013-2019 The Apache Software Foundation
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE.txt`), [Text 90](#text-90-notice-of-arrow-array) (`NOTICE.txt`)

### arrow-schema 54.3.1

- License: Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Apache Arrow \<dev@arrow.apache.org\>
- Copyright:
  - Copyright 2016-2019 The Apache Software Foundation
  - Copyright (C) 2015 Dato, Inc.
  - Copyright (c) 2009 Carnegie Mellon University.
  - Copyright (c) 2009 Google Inc. All rights reserved.
  - Copyright https://code.google.com/p/mman-win32/
  - Copyright (c) 2011 The LevelDB Authors. All rights reserved.
  - Copyright 2001-2009 Kitware, Inc.
  - Copyright 2012-2014 Continuum Analytics, Inc.
  - Copyright (c) 2013-2016, Matt Terry and Matthew Brett; all rights reserved.
  - Copyright (c) 2015 Cloudera, Inc.
  - Copyright (C) 2017-2018 Dremio Corporation
  - Copyright (C) 2007 The Guava Authors
  - Copyright 2000-2019 Kitware, Inc. and Contributors
  - Copyright 2016 The Apache Software Foundation
  - Copyright 2013-2019 The Apache Software Foundation
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE.txt`), [Text 90](#text-90-notice-of-arrow-array) (`NOTICE.txt`)

### arrow-select 54.3.1

- License: Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Apache Arrow \<dev@arrow.apache.org\>
- Copyright:
  - Copyright 2016-2019 The Apache Software Foundation
  - Copyright (C) 2015 Dato, Inc.
  - Copyright (c) 2009 Carnegie Mellon University.
  - Copyright (c) 2009 Google Inc. All rights reserved.
  - Copyright https://code.google.com/p/mman-win32/
  - Copyright (c) 2011 The LevelDB Authors. All rights reserved.
  - Copyright 2001-2009 Kitware, Inc.
  - Copyright 2012-2014 Continuum Analytics, Inc.
  - Copyright (c) 2013-2016, Matt Terry and Matthew Brett; all rights reserved.
  - Copyright (c) 2015 Cloudera, Inc.
  - Copyright (C) 2017-2018 Dremio Corporation
  - Copyright (C) 2007 The Guava Authors
  - Copyright 2000-2019 Kitware, Inc. and Contributors
  - Copyright 2016 The Apache Software Foundation
  - Copyright 2013-2019 The Apache Software Foundation
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE.txt`), [Text 90](#text-90-notice-of-arrow-array) (`NOTICE.txt`)

### ash 0.38.0+1.3.281

- License: MIT OR Apache-2.0
- Ships in: Windows app, Linux app
- Authors: Maik Klein \<maikklein@googlemail.com\>, Benjamin Saunders \<ben.e.saunders@gmail.com\>, Marijn Suijten \<marijn@traverseresearch.nl\>
- Copyright:
  - Copyright 2016 Maik Klein
  - Copyright (c) 2016 ASH
- Texts: [Text 2](#text-2-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### async-compression 0.4.52

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Wim Looman \<wim@nemo157.com\>, Allen Bui \<fairingrey@gmail.com\>
- Copyright:
  - Copyright (c) 2018 the rustasync developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 64](#text-64-mit-license) (`LICENSE-MIT`)

### atoi 2.0.0

- License: MIT
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Markus Klein
- Copyright:
  - Copyright (c) 2017
- Texts: [Text 66](#text-66-mit-license) (`LICENSE`)

### atomic-waker 1.1.2

- License: Apache-2.0 OR MIT
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Stjepan Glavina \<stjepang@gmail.com\>, Contributors to futures-rs
- Copyright:
  - Copyright (c) 2016 Alex Crichton
  - Copyright (c) 2017 The Tokio Authors
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`), [Text 67](#text-67-mit-license) (`LICENSE-THIRD-PARTY`)

### atomic_refcell 0.1.14

- License: Apache-2.0 OR MIT
- Ships in: Linux app
- Authors: Bobby Holley \<bobbyholley@gmail.com\>
- Copyright:
  - Copyright (c) 2022 Bobby Holley
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE.APACHE`), [Text 66](#text-66-mit-license) (`LICENSE.MIT`)

### aws-lc-rs 1.19.0

- License: ISC AND (Apache-2.0 OR ISC)
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: AWS-LibCrypto
- Copyright:
  - Copyright Amazon.com, Inc. or its affiliates.
- Texts: [Text 100](#text-100-several-licenses-apache-license-20-isc-license) (`LICENSE`)

### aws-lc-sys 0.47.0

- License: ISC AND (Apache-2.0 OR ISC) AND Apache-2.0 AND MIT AND BSD-3-Clause AND (Apache-2.0 OR ISC OR MIT) AND (Apache-2.0 OR ISC OR MIT-0)
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: AWS-LC
- Copyright:
  - Copyright Amazon.com, Inc. or its affiliates. All Rights Reserved.
  - Copyright (c) 2014-2024 Google Inc.
  - Copyright (c) 2025-2026 Google Inc.
  - Copyright (c) 1998-2011 The OpenSSL Project. All rights reserved.
  - Copyright (c) 1995-1998 Eric Young (eay@cryptsoft.com). All rights reserved.
  - Copyright (c) The mlkem-native project authors.
  - Copyright (c) The mldsa-native project authors.
  - Copyright (c) 2015-2020 the fiat-crypto authors.
  - Copyright (C) 2017 - 2025, Stephan Mueller \<smueller@chronox.de\>.
  - Copyright 2008 Google Inc.
  - Copyright (c) The Go Authors. All rights reserved.
  - Copyright (c) 2015-2020 the fiat-crypto authors (see https://github.com/mit-plv/fiat-crypto/blob/master/AUTHORS).
- Texts: [Text 64](#text-64-mit-license) (`aws-lc/third_party/fiat/LICENSE`), [Text 97](#text-97-several-licenses-apache-license-20-bsd-3-clause-license-isc-license-mit-license) (`LICENSE`), [Text 97](#text-97-several-licenses-apache-license-20-bsd-3-clause-license-isc-license-mit-license) (`aws-lc/LICENSE`)

### axum 0.8.9

- License: MIT
- Ships in: Docker image, macOS app, Windows app, Linux app
- Copyright:
  - Copyright (c) 2019 axum Contributors
- Texts: [Text 63](#text-63-mit-license) (`LICENSE`)

### axum-core 0.5.6

- License: MIT
- Ships in: Docker image, macOS app, Windows app, Linux app
- Copyright:
  - Copyright (c) 2019–2025 axum Contributors
- Texts: [Text 66](#text-66-mit-license) (`LICENSE`)

### base62 2.2.6

- License: MIT
- Ships in: macOS app, Windows app, Linux app, web UI
- Authors: François Bernier \<frankbernier@gmail.com\>, Chai T. Rex \<ChaiTRex@users.noreply.github.com\>
- Copyright:
  - Copyright (c) 2015 François Bernier
- Texts: [Text 63](#text-63-mit-license) (`LICENSE`)

### base64 0.22.1

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Marshall Pierce \<marshall@mpierce.org\>
- Copyright:
  - Copyright (c) 2015 Alice Maz
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 64](#text-64-mit-license) (`LICENSE-MIT`)

### base64 0.23.1

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Marshall Pierce \<marshall@mpierce.org\>
- Copyright:
  - Copyright (c) 2025 Alice Maz, Marshall Pierce
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 64](#text-64-mit-license) (`LICENSE-MIT`)

### bincode 1.3.3

- License: MIT
- Ships in: macOS app, Windows app, Linux app, web UI
- Authors: Ty Overby \<ty@pre-alpha.com\>, Francesco Mazzoli \<f@mazzo.li\>, David Tolnay \<dtolnay@gmail.com\>, Zoey Riordan \<zoey@dos.cafe\>
- Copyright:
  - Copyright (c) 2014 Ty Overby
- Texts: [Text 64](#text-64-mit-license) (`LICENSE.md`)

### bit-set 0.8.0

- License: Apache-2.0 OR MIT
- Ships in: macOS app, Windows app, Linux app, web UI
- Authors: Alexis Beingessner \<a.beingessner@gmail.com\>
- Copyright:
  - Copyright (c) 2023 The Rust Project Developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### bit-set 0.9.1

- License: Apache-2.0 OR MIT
- Ships in: macOS app, Windows app, Linux app, web UI
- Authors: Alexis Beingessner \<a.beingessner@gmail.com\>
- Copyright:
  - Copyright (c) 2026 The Rust Project Developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### bit-vec 0.8.0

- License: Apache-2.0 OR MIT
- Ships in: macOS app, Windows app, Linux app, web UI
- Authors: Alexis Beingessner \<a.beingessner@gmail.com\>
- Copyright:
  - Copyright (c) 2023 The Rust Project Developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### bit-vec 0.9.1

- License: Apache-2.0 OR MIT
- Ships in: macOS app, Windows app, Linux app, web UI
- Authors: Alexis Beingessner \<a.beingessner@gmail.com\>
- Copyright:
  - Copyright (c) 2023 The Rust Project Developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### bitflags 1.3.2

- License: MIT/Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: The Rust Project Developers
- Copyright:
  - Copyright (c) 2014 The Rust Project Developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### bitflags 2.13.2

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Authors: The Rust Project Developers
- Copyright:
  - Copyright (c) 2014 The Rust Project Developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### block-buffer 0.10.4

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Authors: RustCrypto Developers
- Copyright:
  - Copyright (c) 2018-2019 The RustCrypto Project Developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### block-buffer 0.12.1

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: RustCrypto Developers
- Copyright:
  - Copyright (c) 2018-2025 The RustCrypto Project Developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### block2 0.6.2

- License: MIT
- Ships in: macOS app
- Authors: Mads Marquart \<mads@marquart.dk\>
- Copyright:
  - Copyright (c) Mads Marquart \<mads@marquart.dk\>
- Texts: [Text 62](#text-62-licensemd-of-block2) (`LICENSE.md`), [Text 66](#text-66-mit-license) (`standard MIT text`)

### brotli 7.0.0

- License: BSD-3-Clause AND MIT
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Daniel Reiter Horn \<danielrh@dropbox.com\>, The Brotli Authors
- Copyright:
  - Copyright (c) 2016 Dropbox, Inc.
  - Copyright (c) 2009, 2010, 2013-2016 by the Brotli Authors.
- Texts: [Text 13](#text-13-bsd-3-clause-license) (`LICENSE.BSD-3-Clause`), [Text 63](#text-63-mit-license) (`LICENSE.MIT`)

### brotli-decompressor 4.0.3

- License: BSD-3-Clause/MIT
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Daniel Reiter Horn \<danielrh@dropbox.com\>, The Brotli Authors
- Copyright:
  - Copyright (c) 2016 Dropbox, Inc.
- Texts: [Text 13](#text-13-bsd-3-clause-license) (`LICENSE`)

### brotli-decompressor 6.3.2

- License: BSD-3-Clause/MIT
- Ships in: macOS app, Windows app, Linux app, web UI
- Authors: Daniel Reiter Horn \<danielrh@dropbox.com\>, The Brotli Authors
- Copyright:
  - Copyright (c) 2016 Dropbox, Inc.
- Texts: [Text 13](#text-13-bsd-3-clause-license) (`LICENSE`)

### bstr 1.13.1

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Andrew Gallant \<jamslam@gmail.com\>
- Copyright:
  - Copyright (c) 2018-2019 Andrew Gallant
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 26](#text-26-copying-of-bstr) (`COPYING`), [Text 64](#text-64-mit-license) (`LICENSE-MIT`)

### bumpalo 3.20.4

- License: MIT OR Apache-2.0
- Ships in: macOS app, Windows app, Linux app
- Authors: Nick Fitzgerald \<fitzgen@gmail.com\>
- Copyright:
  - Copyright (c) 2019 Nick Fitzgerald
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### bytemuck 1.25.2

- License: Zlib OR Apache-2.0 OR MIT
- Ships in: macOS app, Windows app, Linux app
- Authors: Lokathor \<zefria@gmail.com\>
- Copyright:
  - Copyright (c) 2019 Daniel "Lokathor" Gee.
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 68](#text-68-mit-license) (`LICENSE-MIT`), [Text 112](#text-112-zlib-license) (`LICENSE-ZLIB`)

### byteorder 1.5.0

- License: Unlicense OR MIT
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Andrew Gallant \<jamslam@gmail.com\>
- Copyright:
  - Copyright (c) 2015 Andrew Gallant
- Texts: [Text 25](#text-25-copying-of-aho-corasick) (`COPYING`), [Text 64](#text-64-mit-license) (`LICENSE-MIT`), [Text 108](#text-108-the-unlicense) (`UNLICENSE`)

### byteorder-lite 0.1.0

- License: Unlicense OR MIT
- Ships in: macOS app, Windows app, Linux app
- Copyright:
  - Copyright (c) 2015 Andrew Gallant
- Texts: [Text 64](#text-64-mit-license) (`LICENSE-MIT`), [Text 108](#text-108-the-unlicense) (`UNLICENSE`)

### bytes 1.12.1

- License: MIT
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Authors: Carl Lerche \<me@carllerche.com\>, Sean McArthur \<sean@seanmonstar.com\>
- Copyright:
  - Copyright (c) 2018 Carl Lerche
- Texts: [Text 63](#text-63-mit-license) (`LICENSE`)

### cairo-rs 0.22.11

- License: MIT
- Ships in: Linux app
- Authors: The gtk-rs Project Developers
- Texts: [Text 30](#text-30-copyright-of-cairo-rs) (`COPYRIGHT`), [Text 63](#text-63-mit-license) (`LICENSE`)

### cairo-sys-rs 0.22.9

- License: MIT
- Ships in: Linux app
- Authors: The gtk-rs Project Developers
- Texts: [Text 63](#text-63-mit-license) (`LICENSE`)

### cap-primitives 4.0.3

- License: Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Dan Gohman \<dev@sunfishcode.online\>, Jakub Konka \<kubkon@jakubkonka.com\>
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 1](#text-1-apache-license-20) (`LICENSE-Apache-2.0_WITH_LLVM-exception`), [Text 31](#text-31-copyright-of-cap-primitives) (`COPYRIGHT`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### cap-std 4.0.3

- License: Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Dan Gohman \<dev@sunfishcode.online\>, Jakub Konka \<kubkon@jakubkonka.com\>
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 1](#text-1-apache-license-20) (`LICENSE-Apache-2.0_WITH_LLVM-exception`), [Text 32](#text-32-copyright-of-cap-std) (`COPYRIGHT`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### cfg-if 1.0.5

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Authors: Alex Crichton \<alex@alexcrichton.com\>
- Copyright:
  - Copyright (c) 2014 Alex Crichton
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### chacha20 0.10.2

- License: MIT OR Apache-2.0
- Ships in: Docker image
- Authors: RustCrypto Developers
- Copyright:
  - Copyright (c) 2019-2026 The RustCrypto Project Developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### chrono 0.4.45

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Copyright:
  - Copyright (c) 2014, Kang Seonghoon.
- Texts: [Text 101](#text-101-several-licenses-apache-license-20-mit-license) (`LICENSE.txt`)

### codespan-reporting 0.13.1

- License: Apache-2.0
- Ships in: macOS app, Windows app, Linux app, web UI
- Authors: Brendan Zabarauskas \<bjzaba@yahoo.com.au\>
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE`)

### color_quant 1.1.0

- License: MIT
- Ships in: macOS app, Windows app, Linux app
- Authors: nwin \<nwin@users.noreply.github.com\>
- Copyright:
  - Copyright (c) 2016 PistonDevelopers
- Texts: [Text 64](#text-64-mit-license) (`LICENSE`)

### colorchoice 1.0.5

- License: MIT OR Apache-2.0
- Ships in: macOS app, Windows app, Linux app
- Copyright:
  - Copyright (c) Individual contributors
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### compression-codecs 0.4.47

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Wim Looman \<wim@nemo157.com\>, Allen Bui \<fairingrey@gmail.com\>
- Copyright:
  - Copyright (c) 2018 the rustasync developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 64](#text-64-mit-license) (`LICENSE-MIT`)

### compression-core 0.4.34

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Wim Looman \<wim@nemo157.com\>, Allen Bui \<fairingrey@gmail.com\>
- Copyright:
  - Copyright (c) 2018 the rustasync developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 64](#text-64-mit-license) (`LICENSE-MIT`)

### const-oid 0.10.3

- License: Apache-2.0 OR MIT
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: RustCrypto Developers
- Copyright:
  - Copyright (c) 2020-2026 The RustCrypto Project Developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### constant_time_eq 0.6.1

- License: CC0-1.0 OR MIT-0 OR Apache-2.0
- Ships in: macOS app, Windows app, Linux app
- Authors: Cesar Eduardo Barros \<cesarb@cesarb.eti.br\>
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 24](#text-24-cc0-10-universal) (`LICENSE-CC0`), [Text 87](#text-87-mit-no-attribution) (`LICENSE-MIT0`)

### core-foundation 0.10.1

- License: MIT OR Apache-2.0
- Ships in: macOS app
- Authors: The Servo Project Developers
- Copyright:
  - Copyright (c) 2012-2013 Mozilla Foundation
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### core-foundation 0.9.4

- License: MIT OR Apache-2.0
- Ships in: macOS app
- Authors: The Servo Project Developers
- Copyright:
  - Copyright (c) 2012-2013 Mozilla Foundation
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### core-foundation-sys 0.8.7

- License: MIT OR Apache-2.0
- Ships in: macOS app
- Authors: The Servo Project Developers
- Copyright:
  - Copyright (c) 2012-2013 Mozilla Foundation
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### core_detect 1.0.0

- License: MIT/Apache-2.0
- Ships in: Docker image (amd64), macOS app (Intel), Windows app, Linux app
- Authors: Thom Chiovoloni \<chiovolonit@gmail.com\>
- Copyright:
  - Copyright (c) 2017-2020 The Rust Project Developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### core_maths 0.1.1

- License: MIT
- Ships in: macOS app, Windows app, Linux app
- Authors: Robert Bastian \<me@robertbastian.dev
- Copyright:
  - Copyright (c) 2024 Robert Bastian
- Texts: [Text 66](#text-66-mit-license) (`LICENSE`)

### cpufeatures 0.2.17

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: RustCrypto Developers
- Copyright:
  - Copyright (c) 2020-2025 The RustCrypto Project Developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### cpufeatures 0.3.1

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: RustCrypto Developers
- Copyright:
  - Copyright (c) 2020-2026 The RustCrypto Project Developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### crc 3.4.0

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Rui Hu \<code@mrhooray.com\>, Akhil Velagapudi \<4@4khil.com\>
- Copyright:
  - Copyright (c) 2017 crc-rs Developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 66](#text-66-mit-license) (`LICENSE-MIT`)

### crc-catalog 2.5.0

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Akhil Velagapudi \<akhilvelagapudi@gmail.com\>
- Copyright:
  - Copyright 2019 Akhil Velagapudi
  - Copyright (c) 2019 Akhil Velagapudi
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSES/Apache-2.0.txt`), [Text 66](#text-66-mit-license) (`LICENSES/MIT.txt`)

### crc32fast 1.5.5

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Authors: Sam Rijs \<srijs@airpost.net\>, Alex Crichton \<alex@alexcrichton.com\>
- Copyright:
  - Copyright (c) 2018 Sam Rijs, Alex Crichton and contributors
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 66](#text-66-mit-license) (`LICENSE-MIT`)

### crossbeam-channel 0.5.17

- License: MIT OR Apache-2.0
- Ships in: macOS app, Windows app, Linux app, web UI
- Copyright:
  - Copyright (c) 2019 The Crossbeam Project Developers
  - Copyright (c) 2009 The Go Authors. All rights reserved.
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 64](#text-64-mit-license) (`LICENSE-MIT`), [Text 98](#text-98-several-licenses-apache-license-20-bsd-3-clause-license-mit-license) (`LICENSE-THIRD-PARTY`)

### crossbeam-queue 0.3.14

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Copyright:
  - Copyright (c) 2019 The Crossbeam Project Developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 64](#text-64-mit-license) (`LICENSE-MIT`)

### crossbeam-utils 0.8.23

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Copyright:
  - Copyright (c) 2019 The Crossbeam Project Developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 64](#text-64-mit-license) (`LICENSE-MIT`)

### crypto-common 0.1.7

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Authors: RustCrypto Developers
- Copyright:
  - Copyright (c) 2021 RustCrypto Developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### crypto-common 0.2.2

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: RustCrypto Developers
- Copyright:
  - Copyright (c) 2021-2026 RustCrypto Developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### csv 1.4.0

- License: Unlicense/MIT
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Andrew Gallant \<jamslam@gmail.com\>
- Copyright:
  - Copyright (c) 2015 Andrew Gallant
- Texts: [Text 25](#text-25-copying-of-aho-corasick) (`COPYING`), [Text 64](#text-64-mit-license) (`LICENSE-MIT`), [Text 108](#text-108-the-unlicense) (`UNLICENSE`)

### csv-core 0.1.13

- License: Unlicense/MIT
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Andrew Gallant \<jamslam@gmail.com\>
- Copyright:
  - Copyright (c) 2015 Andrew Gallant
- Texts: [Text 25](#text-25-copying-of-aho-corasick) (`COPYING`), [Text 64](#text-64-mit-license) (`LICENSE-MIT`), [Text 108](#text-108-the-unlicense) (`UNLICENSE`)

### curve25519-dalek 4.1.3

- License: BSD-3-Clause
- Ships in: macOS app, Windows app, Linux app
- Authors: Isis Lovecruft \<isis@patternsinthevoid.net\>, Henry de Valence \<hdevalence@hdevalence.ca\>
- Copyright:
  - Copyright (c) 2016-2021 isis agora lovecruft. All rights reserved.
  - Copyright (c) 2016-2021 Henry de Valence. All rights reserved.
  - Copyright (c) 2012 The Go Authors. All rights reserved.
- Texts: [Text 14](#text-14-bsd-3-clause-license) (`LICENSE`)

### data-encoding 2.11.1

- License: MIT
- Ships in: macOS app, Windows app, Linux app
- Copyright:
  - Copyright (c) 2015-2020 Julien Cretin
  - Copyright (c) 2017-2020 Google Inc.
- Texts: [Text 64](#text-64-mit-license) (`LICENSE`)

### data-url 0.3.2

- License: MIT OR Apache-2.0
- Ships in: macOS app, Windows app, Linux app
- Authors: Simon Sapin \<simon.sapin@exyr.org\>
- Copyright:
  - Copyright (c) 2013-2025 The rust-url developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### digest 0.10.7

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Authors: RustCrypto Developers
- Copyright:
  - Copyright (c) 2017 Artyom Pavlov
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### digest 0.11.3

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: RustCrypto Developers
- Copyright:
  - Copyright (c) 2017-2025 RustCrypto Developers
  - Copyright (c) 2017 Artyom Pavlov
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### dirs 6.0.0

- License: MIT OR Apache-2.0
- Ships in: macOS app, Windows app, Linux app
- Authors: Simon Ochsenreither \<simon@ochsenreither.de\>
- Copyright:
  - Copyright (c) 2018-2019 dirs-rs contributors
- Texts: [Text 3](#text-3-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### dirs-sys 0.5.0

- License: MIT OR Apache-2.0
- Ships in: macOS app, Windows app, Linux app
- Authors: Simon Ochsenreither \<simon@ochsenreither.de\>
- Copyright:
  - Copyright (c) 2018-2019 dirs-rs contributors
- Texts: [Text 3](#text-3-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### dispatch2 0.3.1

- License: Zlib OR Apache-2.0 OR MIT
- Ships in: macOS app
- Authors: Mads Marquart \<mads@marquart.dk\>, Mary \<mary@mary.zone\>
- Copyright:
  - Copyright (c) Mads Marquart \<mads@marquart.dk\>, Mary \<mary@mary.zone\>
- Texts: [Text 62](#text-62-licensemd-of-block2) (`LICENSE.md`), [Text 66](#text-66-mit-license) (`standard MIT text`)

### dlib 0.5.3

- License: MIT
- Ships in: Linux app
- Authors: Elinor Berger \<elinor@safaradeg.net\>
- Copyright:
  - Copyright (c) 2015 Victor Berger
- Texts: [Text 63](#text-63-mit-license) (`LICENSE.txt`)

### dyn-clone 1.0.20

- License: MIT OR Apache-2.0
- Ships in: Docker image
- Authors: David Tolnay \<dtolnay@gmail.com\>
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### ed25519 2.2.3

- License: Apache-2.0 OR MIT
- Ships in: macOS app, Windows app, Linux app
- Authors: RustCrypto Developers
- Copyright:
  - Copyright 2018-2022 RustCrypto Developers
  - Copyright (c) 2018-2023 RustCrypto Developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### ed25519-dalek 2.2.0

- License: BSD-3-Clause
- Ships in: macOS app, Windows app, Linux app
- Authors: isis lovecruft \<isis@patternsinthevoid.net\>, Tony Arcieri \<bascule@gmail.com\>, Michael Rosenberg \<michael@mrosenberg.pub\>
- Copyright:
  - Copyright (c) 2017-2019 isis agora lovecruft. All rights reserved.
- Texts: [Text 15](#text-15-bsd-3-clause-license) (`LICENSE`)

### either 1.19.0

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Copyright:
  - Copyright (c) 2015
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### encoding_rs 0.8.44

- License: (Apache-2.0 OR MIT) AND BSD-3-Clause
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Henri Sivonen \<hsivonen@hsivonen.fi\>
- Copyright:
  - Copyright Mozilla Foundation
  - Copyright © WHATWG (Apple, Google, Mozilla, Microsoft).
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 15](#text-15-bsd-3-clause-license) (`LICENSE-WHATWG`), [Text 33](#text-33-copyright-of-encoding_rs) (`COPYRIGHT`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### env_filter 2.1.0

- License: MIT OR Apache-2.0
- Ships in: macOS app, Windows app, Linux app
- Copyright:
  - Copyright Individual contributors
  - Copyright (c) Individual contributors
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### env_logger 0.11.12

- License: MIT OR Apache-2.0
- Ships in: macOS app, Windows app, Linux app
- Copyright:
  - Copyright Individual contributors
  - Copyright (c) Individual contributors
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### equivalent 1.0.3

- License: Apache-2.0 OR MIT
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Copyright:
  - Copyright (c) 2016--2023
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### errno 0.3.15

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Linux app
- Authors: Chris Wong \<lambda.fairy@gmail.com\>, Dan Gohman \<dev@sunfishcode.online\>
- Copyright:
  - Copyright (c) 2014 Chris Wong
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### event-listener 5.4.2

- License: Apache-2.0 OR MIT
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Stjepan Glavina \<stjepang@gmail.com\>, John Nunley \<dev@notgull.net\>
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### fancy-regex 0.16.2

- License: MIT
- Ships in: macOS app, Windows app, Linux app, web UI
- Authors: Raph Levien \<raph@google.com\>, Robin Stocker \<robin@nibor.org\>, Keith Hall \<keith.hall@available.systems\>
- Copyright:
  - Copyright 2015 The Fancy Regex Authors.
- Texts: [Text 70](#text-70-mit-license) (`LICENSE`)

### fancy-regex 0.20.2

- License: MIT
- Ships in: macOS app, Windows app, Linux app, web UI
- Authors: Raph Levien \<raph@google.com\>, Robin Stocker \<robin@nibor.org\>, Keith Hall \<keith.hall@available.systems\>
- Copyright:
  - Copyright 2015 The Fancy Regex Authors.
- Texts: [Text 70](#text-70-mit-license) (`LICENSE`)

### fastrand 2.5.0

- License: Apache-2.0 OR MIT
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Stjepan Glavina \<stjepang@gmail.com\>
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### fdeflate 0.3.7

- License: MIT OR Apache-2.0
- Ships in: macOS app, Windows app, Linux app
- Authors: The image-rs Developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 66](#text-66-mit-license) (`LICENSE-MIT`)

### field-offset 0.3.6

- License: MIT OR Apache-2.0
- Ships in: Linux app
- Authors: Diggory Blake \<diggsey@googlemail.com\>
- Copyright:
  - Copyright (c) 2016-2021 Diggory Blake, and other contributors.
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 66](#text-66-mit-license) (`LICENSE-MIT`)

### filetime 0.2.30

- License: MIT/Apache-2.0
- Ships in: macOS app, Windows app, Linux app
- Authors: Alex Crichton \<alex@alexcrichton.com\>
- Copyright:
  - Copyright (c) 2014 Alex Crichton
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### flatbuffers 24.12.23

- License: Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Robert Winslow \<hello@rwinslow.com\>, FlatBuffers Maintainers
- Copyright:
  - Copyright 2021 Google Inc. All rights reserved.
  - Copyright 2018 Google Inc. All rights reserved.
  - Copyright 2020 Google Inc. All rights reserved.
- Texts: [Text 1](#text-1-apache-license-20) (`standard Apache-2.0 text`)

### flate2 1.1.11

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Authors: Alex Crichton \<alex@alexcrichton.com\>, Josh Triplett \<josh@joshtriplett.org\>
- Copyright:
  - Copyright (c) 2014-2026 Alex Crichton
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### float-cmp 0.9.0

- License: MIT
- Ships in: macOS app, Windows app, Linux app
- Authors: Mike Dilger \<mike@mikedilger.com\>
- Copyright:
  - Copyright (c) 2014-2020 Optimal Computing (NZ) Ltd
- Texts: [Text 63](#text-63-mit-license) (`LICENSE`)

### flume 0.11.1

- License: Apache-2.0/MIT
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Joshua Barretto \<joshua.s.barretto@gmail.com\>
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### fnv 1.0.7

- License: Apache-2.0 / MIT
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Authors: Alex Crichton \<alex@alexcrichton.com\>
- Copyright:
  - Copyright (c) 2017 Contributors
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### foldhash 0.1.5

- License: Zlib
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Authors: Orson Peters \<orsonpeters@gmail.com\>
- Copyright:
  - Copyright (c) 2024 Orson Peters
- Texts: [Text 112](#text-112-zlib-license) (`LICENSE`)

### foldhash 0.2.0

- License: Zlib
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Authors: Orson Peters \<orsonpeters@gmail.com\>
- Copyright:
  - Copyright (c) 2024 Orson Peters
- Texts: [Text 112](#text-112-zlib-license) (`LICENSE`)

### fontconfig-parser 0.5.8

- License: MIT
- Ships in: Linux app
- Copyright:
  - Copyright (c) 2021 Riey
- Texts: [Text 66](#text-66-mit-license) (`LICENSE`)

### fontdb 0.23.0

- License: MIT
- Ships in: macOS app, Windows app, Linux app
- Authors: Yevhenii Reizner \<razrfalcon@gmail.com\>
- Copyright:
  - Copyright (c) 2020 Yevhenii Reizner
- Texts: [Text 64](#text-64-mit-license) (`LICENSE`)

### form_urlencoded 1.2.2

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Authors: The rust-url developers
- Copyright:
  - Copyright (c) 2013-2016 The rust-url developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### fs-set-times 0.20.3

- License: Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Dan Gohman \<dev@sunfishcode.online\>
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 1](#text-1-apache-license-20) (`LICENSE-Apache-2.0_WITH_LLVM-exception`), [Text 34](#text-34-copyright-of-fs-set-times) (`COPYRIGHT`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### futf 0.1.5

- License: MIT / Apache-2.0
- Ships in: macOS app, Windows app, Linux app, web UI
- Authors: Keegan McAllister \<kmcallister@mozilla.com\>
- Copyright:
  - Copyright (c) 2015 Keegan McAllister
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### futures 0.3.34

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Copyright:
  - Copyright (c) 2016 Alex Crichton
  - Copyright (c) 2017 The Tokio Authors
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### futures-channel 0.3.34

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Copyright:
  - Copyright (c) 2016 Alex Crichton
  - Copyright (c) 2017 The Tokio Authors
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### futures-core 0.3.34

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Copyright:
  - Copyright (c) 2016 Alex Crichton
  - Copyright (c) 2017 The Tokio Authors
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### futures-executor 0.3.34

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Copyright:
  - Copyright (c) 2016 Alex Crichton
  - Copyright (c) 2017 The Tokio Authors
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### futures-intrusive 0.5.0

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Matthias Einwag \<matthias.einwag@live.com\>
- Copyright:
  - Copyright (c) 2019 Matthias Einwag
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### futures-io 0.3.34

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Copyright:
  - Copyright (c) 2016 Alex Crichton
  - Copyright (c) 2017 The Tokio Authors
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### futures-sink 0.3.34

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Copyright:
  - Copyright (c) 2016 Alex Crichton
  - Copyright (c) 2017 The Tokio Authors
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### futures-task 0.3.34

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Copyright:
  - Copyright (c) 2016 Alex Crichton
  - Copyright (c) 2017 The Tokio Authors
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### futures-util 0.3.34

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Copyright:
  - Copyright (c) 2016 Alex Crichton
  - Copyright (c) 2017 The Tokio Authors
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### gdk-pixbuf 0.22.11

- License: MIT
- Ships in: Linux app
- Authors: The gtk-rs Project Developers
- Texts: [Text 30](#text-30-copyright-of-cairo-rs) (`COPYRIGHT`), [Text 63](#text-63-mit-license) (`LICENSE`)

### gdk-pixbuf-sys 0.22.9

- License: MIT
- Ships in: Linux app
- Authors: The gtk-rs Project Developers
- Texts: [Text 63](#text-63-mit-license) (`LICENSE`)

### gdk4 0.11.5

- License: MIT
- Ships in: Linux app
- Authors: The gtk-rs Project Developers
- Texts: [Text 30](#text-30-copyright-of-cairo-rs) (`COPYRIGHT`), [Text 63](#text-63-mit-license) (`LICENSE`)

### gdk4-sys 0.11.5

- License: MIT
- Ships in: Linux app
- Authors: The gtk-rs Project Developers
- Texts: [Text 63](#text-63-mit-license) (`LICENSE`)

### generic-array 0.14.7

- License: MIT
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Authors: Bartłomiej Kamiński \<fizyk20@gmail.com\>, Aaron Trent \<novacrazy@gmail.com\>
- Copyright:
  - Copyright (c) 2015 Bartłomiej Kamiński
- Texts: [Text 64](#text-64-mit-license) (`LICENSE`)

### getrandom 0.2.17

- License: MIT OR Apache-2.0
- Ships in: macOS app, Windows app, Linux app
- Authors: The Rand Project Developers
- Copyright:
  - Copyright (c) 2018-2024 The rust-random Project Developers
  - Copyright (c) 2014 The Rust Project Developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### getrandom 0.3.4

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: The Rand Project Developers
- Copyright:
  - Copyright (c) 2018-2025 The rust-random Project Developers
  - Copyright (c) 2014 The Rust Project Developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### getrandom 0.4.3

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: The Rand Project Developers
- Copyright:
  - Copyright (c) 2018-2026 The rust-random Project Developers
  - Copyright (c) 2014 The Rust Project Developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### gif 0.14.2

- License: MIT OR Apache-2.0
- Ships in: macOS app, Windows app, Linux app
- Authors: The image-rs Developers
- Copyright:
  - Copyright (c) 2015 nwin
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 64](#text-64-mit-license) (`LICENSE-MIT`)

### gio 0.22.11

- License: MIT
- Ships in: Linux app
- Authors: The gtk-rs Project Developers
- Texts: [Text 30](#text-30-copyright-of-cairo-rs) (`COPYRIGHT`), [Text 63](#text-63-mit-license) (`LICENSE`)

### gio-sys 0.22.11

- License: MIT
- Ships in: Linux app
- Authors: The gtk-rs Project Developers
- Texts: [Text 63](#text-63-mit-license) (`LICENSE`)

### glib 0.22.11

- License: MIT
- Ships in: Linux app
- Authors: The gtk-rs Project Developers
- Texts: [Text 30](#text-30-copyright-of-cairo-rs) (`COPYRIGHT`), [Text 63](#text-63-mit-license) (`LICENSE`)

### glib-sys 0.22.11

- License: MIT
- Ships in: Linux app
- Authors: The gtk-rs Project Developers
- Texts: [Text 63](#text-63-mit-license) (`LICENSE`)

### globset 0.4.21

- License: Unlicense OR MIT
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Andrew Gallant \<jamslam@gmail.com\>
- Copyright:
  - Copyright (c) 2015 Andrew Gallant
- Texts: [Text 25](#text-25-copying-of-aho-corasick) (`COPYING`), [Text 64](#text-64-mit-license) (`LICENSE-MIT`), [Text 108](#text-108-the-unlicense) (`UNLICENSE`)

### glow 0.17.0

- License: MIT OR Apache-2.0 OR Zlib
- Ships in: Windows app, Linux app
- Authors: Joshua Groves \<josh@joshgroves.com\>, Dzmitry Malyshau \<kvarkus@gmail.com\>
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`), [Text 112](#text-112-zlib-license) (`LICENSE-ZLIB`)

### glutin_wgl_sys 0.6.1

- License: Apache-2.0
- Ships in: Windows app
- Authors: Kirill Chibisov \<contact@kchibisov.com\>
- Copyright:
  - Copyright 2022 Kirill Chibisov
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE`)

### gobject-sys 0.22.9

- License: MIT
- Ships in: Linux app
- Authors: The gtk-rs Project Developers
- Texts: [Text 63](#text-63-mit-license) (`LICENSE`)

### gpu-allocator 0.28.0

- License: MIT OR Apache-2.0
- Ships in: Windows app, Linux app
- Authors: Traverse Research \<opensource@traverseresearch.nl\>
- Copyright:
  - Copyright 2021 Traverse Research B.V.
  - Copyright (c) 2021 Traverse Research B.V.
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### gpu-descriptor 0.3.2

- License: MIT OR Apache-2.0
- Ships in: Windows app, Linux app
- Authors: Zakarum \<zakarumych@ya.ru\>
- Copyright:
  - Copyright 2020 The gpu-descriptor Project Developers
  - Copyright (c) 2020 The gpu-descriptor project developers
- Texts: [Text 27](#text-27-copying-of-gpu-descriptor) (`COPYING`), [Text 63](#text-63-mit-license) (`license-MIT`)

### gpu-descriptor-types 0.2.0

- License: MIT OR Apache-2.0
- Ships in: Windows app, Linux app
- Authors: Zakarum \<zakarumych@ya.ru\>
- Copyright:
  - Copyright 2020 The gpu-descriptor Project Developers
  - Copyright (c) 2020 The gpu-descriptor project developers
- Texts: [Text 27](#text-27-copying-of-gpu-descriptor) (`COPYING`), [Text 63](#text-63-mit-license) (`license-MIT`)

### graphene-rs 0.22.8

- License: MIT
- Ships in: Linux app
- Authors: The gtk-rs Project Developers
- Texts: [Text 30](#text-30-copyright-of-cairo-rs) (`COPYRIGHT`), [Text 63](#text-63-mit-license) (`LICENSE`)

### graphene-sys 0.22.9

- License: MIT
- Ships in: Linux app
- Authors: The gtk-rs Project Developers
- Texts: [Text 63](#text-63-mit-license) (`LICENSE`)

### gsk4 0.11.5

- License: MIT
- Ships in: Linux app
- Authors: The gtk-rs Project Developers
- Texts: [Text 30](#text-30-copyright-of-cairo-rs) (`COPYRIGHT`), [Text 63](#text-63-mit-license) (`LICENSE`)

### gsk4-sys 0.11.5

- License: MIT
- Ships in: Linux app
- Authors: The gtk-rs Project Developers
- Texts: [Text 63](#text-63-mit-license) (`LICENSE`)

### gstreamer 0.25.4

- License: MIT OR Apache-2.0
- Ships in: Linux app
- Authors: Sebastian Dröge \<sebastian@centricular.com\>
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 35](#text-35-copyright-of-gstreamer) (`COPYRIGHT`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### gstreamer-app 0.25.2

- License: MIT OR Apache-2.0
- Ships in: Linux app
- Authors: Sebastian Dröge \<sebastian@centricular.com\>
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 35](#text-35-copyright-of-gstreamer) (`COPYRIGHT`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### gstreamer-app-sys 0.25.4

- License: MIT
- Ships in: Linux app
- Authors: Sebastian Dröge \<sebastian@centricular.com\>
- Texts: [Text 35](#text-35-copyright-of-gstreamer) (`COPYRIGHT`), [Text 63](#text-63-mit-license) (`LICENSE`)

### gstreamer-audio 0.25.4

- License: MIT OR Apache-2.0
- Ships in: Linux app
- Authors: Sebastian Dröge \<sebastian@centricular.com\>
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 35](#text-35-copyright-of-gstreamer) (`COPYRIGHT`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### gstreamer-audio-sys 0.25.4

- License: MIT
- Ships in: Linux app
- Authors: Sebastian Dröge \<sebastian@centricular.com\>
- Texts: [Text 35](#text-35-copyright-of-gstreamer) (`COPYRIGHT`), [Text 63](#text-63-mit-license) (`LICENSE`)

### gstreamer-base 0.25.4

- License: MIT OR Apache-2.0
- Ships in: Linux app
- Authors: Sebastian Dröge \<sebastian@centricular.com\>
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 35](#text-35-copyright-of-gstreamer) (`COPYRIGHT`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### gstreamer-base-sys 0.25.4

- License: MIT
- Ships in: Linux app
- Authors: Sebastian Dröge \<sebastian@centricular.com\>
- Texts: [Text 35](#text-35-copyright-of-gstreamer) (`COPYRIGHT`), [Text 63](#text-63-mit-license) (`LICENSE`)

### gstreamer-sys 0.25.4

- License: MIT
- Ships in: Linux app
- Authors: Sebastian Dröge \<sebastian@centricular.com\>
- Texts: [Text 35](#text-35-copyright-of-gstreamer) (`COPYRIGHT`), [Text 63](#text-63-mit-license) (`LICENSE`)

### gtk4 0.11.5

- License: MIT
- Ships in: Linux app
- Authors: The gtk-rs Project Developers
- Texts: [Text 30](#text-30-copyright-of-cairo-rs) (`COPYRIGHT`), [Text 63](#text-63-mit-license) (`LICENSE`)

### gtk4-sys 0.11.5

- License: MIT
- Ships in: Linux app
- Authors: The gtk-rs Project Developers
- Texts: [Text 63](#text-63-mit-license) (`LICENSE`)

### h2 0.4.20

- License: MIT
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Carl Lerche \<me@carllerche.com\>, Sean McArthur \<sean@seanmonstar.com\>
- Copyright:
  - Copyright (c) 2017 h2 authors
- Texts: [Text 63](#text-63-mit-license) (`LICENSE`)

### half 2.7.1

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Authors: Kathryn Long \<squeeself@gmail.com\>
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 66](#text-66-mit-license) (`LICENSE-MIT`)

### hashbrown 0.15.5

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Authors: Amanieu d'Antras \<amanieu@gmail.com\>
- Copyright:
  - Copyright (c) 2016 Amanieu d'Antras
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### hashbrown 0.16.1

- License: MIT OR Apache-2.0
- Ships in: macOS app, Windows app, Linux app, web UI
- Authors: Amanieu d'Antras \<amanieu@gmail.com\>
- Copyright:
  - Copyright (c) 2016 Amanieu d'Antras
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### hashbrown 0.17.1

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Copyright:
  - Copyright (c) 2016 Amanieu d'Antras
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### hashlink 0.10.0

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: kyren \<kerriganw@gmail.com\>
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 71](#text-71-mit-license) (`LICENSE-MIT`)

### hexf-parse 0.2.1

- License: CC0-1.0
- Ships in: macOS app, Windows app, Linux app, web UI
- Authors: Kang Seonghoon \<public+rust@mearie.org\>
- Texts: [Text 24](#text-24-cc0-10-universal) (`standard CC0-1.0 text`)

### html5ever 0.27.0

- License: MIT OR Apache-2.0
- Ships in: macOS app, Windows app, Linux app, web UI
- Authors: The html5ever Project Developers
- Copyright:
  - Copyright (c) 2014 The html5ever Project Developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### http 1.5.0

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Alex Crichton \<alex@alexcrichton.com\>, Carl Lerche \<me@carllerche.com\>, Sean McArthur \<sean@seanmonstar.com\>
- Copyright:
  - Copyright 2017 http-rs authors
  - Copyright (c) 2017 http-rs authors
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### http-body 1.1.0

- License: MIT
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Carl Lerche \<me@carllerche.com\>, Lucio Franco \<luciofranco14@gmail.com\>, Sean McArthur \<sean@seanmonstar.com\>
- Copyright:
  - Copyright (c) 2019-2026 Sean McArthur & Hyper Contributors
- Texts: [Text 63](#text-63-mit-license) (`LICENSE`)

### http-body-util 0.1.5

- License: MIT
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Carl Lerche \<me@carllerche.com\>, Lucio Franco \<luciofranco14@gmail.com\>, Sean McArthur \<sean@seanmonstar.com\>
- Copyright:
  - Copyright (c) 2019-2026 Sean McArthur & Hyper Contributors
- Texts: [Text 63](#text-63-mit-license) (`LICENSE`)

### httparse 1.10.1

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Sean McArthur \<sean@seanmonstar.com\>
- Copyright:
  - Copyright (c) 2015-2025 Sean McArthur
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### httpdate 1.0.3

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Pyfisch \<pyfisch@posteo.org\>
- Copyright:
  - Copyright (c) 2016 Pyfisch
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### hybrid-array 0.4.15

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: RustCrypto Developers
- Copyright:
  - Copyright (c) 2022-2026 The RustCrypto Project Developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### hyper 1.12.0

- License: MIT
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Sean McArthur \<sean@seanmonstar.com\>
- Copyright:
  - Copyright (c) 2014-2026 Sean McArthur
- Texts: [Text 63](#text-63-mit-license) (`LICENSE`)

### hyper-rustls 0.27.10

- License: Apache-2.0 OR ISC OR MIT
- Ships in: Docker image, macOS app, Windows app, Linux app
- Copyright:
  - Copyright (c) 2016, Joseph Birr-Pixton \<jpixton@gmail.com\>
  - Copyright (c) 2016 Joseph Birr-Pixton \<jpixton@gmail.com\>
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 50](#text-50-isc-license) (`LICENSE-ISC`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### hyper-util 0.1.21

- License: MIT
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Sean McArthur \<sean@seanmonstar.com\>
- Copyright:
  - Copyright (c) 2023-2025 Sean McArthur
- Texts: [Text 63](#text-63-mit-license) (`LICENSE`)

### iana-time-zone 0.1.65

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Linux app
- Authors: Andrew Straw \<strawman@astraw.com\>, René Kijewski \<rene.kijewski@fu-berlin.de\>, Ryan Lopopolo \<rjl@hyperbo.la\>
- Copyright:
  - Copyright 2020 Andrew Straw
  - Copyright (c) 2020 Andrew D. Straw
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### icu_collections 2.4.0

- License: Unicode-3.0
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Authors: The ICU4X Project Developers
- Copyright:
  - Copyright © 2020-2024 Unicode, Inc.
- Texts: [Text 109](#text-109-unicode-license-v3) (`LICENSE`)

### icu_locale_core 2.4.0

- License: Unicode-3.0
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Authors: The ICU4X Project Developers
- Copyright:
  - Copyright © 2020-2024 Unicode, Inc.
- Texts: [Text 109](#text-109-unicode-license-v3) (`LICENSE`)

### icu_normalizer 2.4.0

- License: Unicode-3.0
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Authors: The ICU4X Project Developers
- Copyright:
  - Copyright © 2020-2024 Unicode, Inc.
- Texts: [Text 109](#text-109-unicode-license-v3) (`LICENSE`)

### icu_normalizer_data 2.4.0

- License: Unicode-3.0
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Authors: The ICU4X Project Developers
- Copyright:
  - Copyright © 2020-2024 Unicode, Inc.
- Texts: [Text 109](#text-109-unicode-license-v3) (`LICENSE`)

### icu_properties 2.4.0

- License: Unicode-3.0
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Authors: The ICU4X Project Developers
- Copyright:
  - Copyright © 2020-2024 Unicode, Inc.
- Texts: [Text 109](#text-109-unicode-license-v3) (`LICENSE`)

### icu_properties_data 2.4.0

- License: Unicode-3.0
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Authors: The ICU4X Project Developers
- Copyright:
  - Copyright © 2020-2024 Unicode, Inc.
- Texts: [Text 109](#text-109-unicode-license-v3) (`LICENSE`)

### icu_provider 2.4.0

- License: Unicode-3.0
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Authors: The ICU4X Project Developers
- Copyright:
  - Copyright © 2020-2024 Unicode, Inc.
- Texts: [Text 109](#text-109-unicode-license-v3) (`LICENSE`)

### idna 1.1.0

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Authors: The rust-url developers
- Copyright:
  - Copyright (c) 2013-2025 The rust-url developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### idna_adapter 1.2.2

- License: Apache-2.0 OR MIT
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Authors: The rust-url developers
- Copyright:
  - Copyright (c) The rust-url developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### image 0.25.10

- License: MIT OR Apache-2.0
- Ships in: Windows app, Linux app
- Authors: The image-rs Developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 66](#text-66-mit-license) (`LICENSE-MIT`)

### image-webp 0.2.4

- License: MIT OR Apache-2.0
- Ships in: macOS app, Windows app, Linux app
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 66](#text-66-mit-license) (`LICENSE-MIT`)

### imagesize 0.14.0

- License: MIT
- Ships in: macOS app, Windows app, Linux app
- Authors: Maid Dog \<maiddogsrl@gmail.com\>
- Copyright:
  - Copyright (c) 2017 Maiddog
- Texts: [Text 66](#text-66-mit-license) (`LICENSE`)

### imagesize 0.15.0

- License: MIT
- Ships in: macOS app, Windows app, Linux app, web UI
- Authors: Maid Dog \<maiddogsrl@gmail.com\>
- Copyright:
  - Copyright (c) 2017 Maiddog
- Texts: [Text 66](#text-66-mit-license) (`LICENSE`)

### imara-diff 0.2.0

- License: Apache-2.0
- Ships in: macOS app, Windows app, Linux app, web UI
- Authors: pascalkuthe \<pascalkuthe@pm.me\>
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE`)

### indexmap 2.14.2

- License: Apache-2.0 OR MIT
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Copyright:
  - Copyright (c) 2016--2017
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### integer-encoding 3.0.4

- License: MIT
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Lewin Bormann \<lbo@spheniscida.de\>
- Copyright:
  - Copyright (c) 2016 Google Inc. (lewinb@google.com) -- though not an official
  - Copyright (c) 2018-2020 Lewin Bormann (lbo@spheniscida.de)
- Texts: [Text 72](#text-72-mit-license) (`LICENSE`)

### io-extras 0.19.0

- License: Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Dan Gohman \<dev@sunfishcode.online\>
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 1](#text-1-apache-license-20) (`LICENSE-Apache-2.0_WITH_LLVM-exception`), [Text 36](#text-36-copyright-of-io-extras) (`COPYRIGHT`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### io-lifetimes 2.0.4

- License: Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Dan Gohman \<dev@sunfishcode.online\>
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 1](#text-1-apache-license-20) (`LICENSE-Apache-2.0_WITH_LLVM-exception`), [Text 37](#text-37-copyright-of-io-lifetimes) (`COPYRIGHT`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### io-lifetimes 3.0.1

- License: Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Dan Gohman \<dev@sunfishcode.online\>
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 1](#text-1-apache-license-20) (`LICENSE-Apache-2.0_WITH_LLVM-exception`), [Text 37](#text-37-copyright-of-io-lifetimes) (`COPYRIGHT`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### ipnet 2.12.2

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Kris Price \<kris@krisprice.nz\>
- Copyright:
  - Copyright 2017 Juniper Networks, Inc.
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### is_terminal_polyfill 1.70.2

- License: MIT OR Apache-2.0
- Ships in: macOS app, Windows app, Linux app
- Copyright:
  - Copyright (c) Individual contributors
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### itertools 0.15.0

- License: MIT OR Apache-2.0
- Ships in: Linux app
- Authors: bluss
- Copyright:
  - Copyright (c) 2015
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### itoa 1.0.19

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Authors: David Tolnay \<dtolnay@gmail.com\>
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### jiff 1.0.2

- License: Unlicense OR MIT
- Ships in: macOS app, Windows app, Linux app
- Authors: Andrew Gallant \<jamslam@gmail.com\>
- Copyright:
  - Copyright (c) 2015 Andrew Gallant
- Texts: [Text 25](#text-25-copying-of-aho-corasick) (`COPYING`), [Text 64](#text-64-mit-license) (`LICENSE-MIT`), [Text 108](#text-108-the-unlicense) (`UNLICENSE`)

### jiff-core 1.0.1

- License: Unlicense OR MIT
- Ships in: macOS app, Windows app, Linux app
- Authors: Andrew Gallant \<jamslam@gmail.com\>
- Copyright:
  - Copyright (c) 2015 Andrew Gallant
- Texts: [Text 25](#text-25-copying-of-aho-corasick) (`COPYING`), [Text 64](#text-64-mit-license) (`LICENSE-MIT`), [Text 108](#text-108-the-unlicense) (`UNLICENSE`)

### khronos-egl 6.0.0

- License: MIT/Apache-2.0
- Ships in: Windows app, Linux app
- Authors: Timothée Haudebourg \<author@haudebourg.net\>, Sean Kerr \<sean@metatomic.io\>
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### kstring 2.0.5

- License: MIT OR Apache-2.0
- Ships in: Linux app
- Copyright:
  - Copyright (c) Individual contributors
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### kurbo 0.13.1

- License: Apache-2.0 OR MIT
- Ships in: macOS app, Windows app, Linux app
- Copyright:
  - Copyright (c) 2018 Raph Levien
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### lazy_static 1.5.1

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Marvin Löbel \<loebel.marvin@gmail.com\>
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### lexical-core 1.0.6

- License: MIT/Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Alex Huszagh \<ahuszagh@gmail.com\>
- Copyright:
  - Copyright (c) 2009 The Go Authors. All rights reserved.
  - Copyright 2014, the V8 project authors. All rights reserved.
  - Copyright (c) 2013 Andreas Samoljuk
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`), [Text 99](#text-99-several-licenses-apache-license-20-boost-software-license-10-bsd-3-clause-license-mit-license) (`LICENSE.md`)

### lexical-parse-float 1.0.6

- License: MIT/Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Alex Huszagh \<ahuszagh@gmail.com\>
- Copyright:
  - Copyright (c) 2009 The Go Authors. All rights reserved.
  - Copyright 2014, the V8 project authors. All rights reserved.
  - Copyright (c) 2013 Andreas Samoljuk
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`), [Text 99](#text-99-several-licenses-apache-license-20-boost-software-license-10-bsd-3-clause-license-mit-license) (`LICENSE.md`)

### lexical-parse-integer 1.0.6

- License: MIT/Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Alex Huszagh \<ahuszagh@gmail.com\>
- Copyright:
  - Copyright (c) 2009 The Go Authors. All rights reserved.
  - Copyright 2014, the V8 project authors. All rights reserved.
  - Copyright (c) 2013 Andreas Samoljuk
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`), [Text 99](#text-99-several-licenses-apache-license-20-boost-software-license-10-bsd-3-clause-license-mit-license) (`LICENSE.md`)

### lexical-util 1.0.7

- License: MIT/Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Alex Huszagh \<ahuszagh@gmail.com\>
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### lexical-write-float 1.0.6

- License: MIT/Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Alex Huszagh \<ahuszagh@gmail.com\>
- Copyright:
  - Copyright (c) 2009 The Go Authors. All rights reserved.
  - Copyright 2014, the V8 project authors. All rights reserved.
  - Copyright (c) 2013 Andreas Samoljuk
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`), [Text 99](#text-99-several-licenses-apache-license-20-boost-software-license-10-bsd-3-clause-license-mit-license) (`LICENSE.md`)

### lexical-write-integer 1.0.6

- License: MIT/Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Alex Huszagh \<ahuszagh@gmail.com\>
- Copyright:
  - Copyright (c) 2009 The Go Authors. All rights reserved.
  - Copyright 2014, the V8 project authors. All rights reserved.
  - Copyright (c) 2013 Andreas Samoljuk
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`), [Text 99](#text-99-several-licenses-apache-license-20-boost-software-license-10-bsd-3-clause-license-mit-license) (`LICENSE.md`)

### libc 0.2.191

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Copyright:
  - Copyright (c) The Rust Project Developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### libloading 0.8.9

- License: ISC
- Ships in: Windows app, Linux app
- Authors: Simonas Kazlauskas \<libloading@kazlauskas.me\>
- Copyright:
  - Copyright © 2015, Simonas Kazlauskas
- Texts: [Text 51](#text-51-isc-license) (`LICENSE`)

### libm 0.2.16

- License: MIT
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Authors: Alex Crichton \<alex@alexcrichton.com\>, Amanieu d'Antras \<amanieu@gmail.com\>, Jorge Aparicio \<japaricious@gmail.com\>, Trevor Gross \<tg@trevorgross.com\>
- Copyright:
  - Copyright (c) 2018 Jorge Aparicio
  - copyright:
  - Copyright © 2005-2020 Rich Felker, et al.
  - Copyright © 1993,2004 Sun Microsystems or
  - Copyright © 2003-2011 David Schultz or
  - Copyright © 2003-2009 Steven G. Kargl or
  - Copyright © 2003-2009 Bruce D. Evans or
  - Copyright © 2008 Stephen L. Moshier or
  - Copyright © 2017-2018 Arm Limited
- Texts: [Text 102](#text-102-several-licenses-apache-license-20-mit-license) (`LICENSE.txt`)

### libsqlite3-sys 0.30.1

- License: MIT
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: The rusqlite developers
- Copyright:
  - Copyright (c) 2014-2021 The rusqlite developers
- Texts: [Text 63](#text-63-mit-license) (`LICENSE`), [Text 93](#text-93-notice-in-the-source-of-libsqlite3-sys) (`sqlite3/sqlite3.c: notice`)

### linux-raw-sys 0.12.1

- License: Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT
- Ships in: Docker image, Linux app
- Authors: Dan Gohman \<dev@sunfishcode.online\>
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 1](#text-1-apache-license-20) (`LICENSE-Apache-2.0_WITH_LLVM-exception`), [Text 38](#text-38-copyright-of-linux-raw-sys) (`COPYRIGHT`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### litemap 0.8.3

- License: Unicode-3.0
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Authors: The ICU4X Project Developers
- Copyright:
  - Copyright © 2020-2024 Unicode, Inc.
- Texts: [Text 109](#text-109-unicode-license-v3) (`LICENSE`)

### lock_api 0.4.14

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Authors: Amanieu d'Antras \<amanieu@gmail.com\>
- Copyright:
  - Copyright (c) 2016 The Rust Project Developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### log 0.4.35

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Authors: The Rust Project Developers
- Copyright:
  - Copyright (c) 2014 The Rust Project Developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### lz4_flex 0.11.7

- License: MIT
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Pascal Seitz \<pascal.seitz@gmail.com\>, Arthur Silva \<arthurprs@gmail.com\>, ticki \<Ticki@users.noreply.github.com\>
- Copyright:
  - Copyright (c) 2020 Pascal Seitz
- Texts: [Text 64](#text-64-mit-license) (`LICENSE`)

### mac 0.1.1

- License: MIT/Apache-2.0
- Ships in: macOS app, Windows app, Linux app, web UI
- Authors: Jonathan Reem \<jonathan.reem@gmail.com\>
- Copyright:
  - Copyright (c) Jonathan Reem \<jonathan.reem@gmail.com\>
- Texts: [Text 66](#text-66-mit-license) (`standard MIT text`)

### markdown 1.0.0

- License: MIT
- Ships in: macOS app, Windows app, Linux app, web UI
- Authors: Titus Wormer \<tituswormer@gmail.com\>
- Copyright:
  - Copyright (c) 2022 Titus Wormer \<tituswormer@gmail.com\>
- Texts: [Text 73](#text-73-mit-license) (`license`)

### markup5ever 0.12.1

- License: MIT OR Apache-2.0
- Ships in: macOS app, Windows app, Linux app, web UI
- Authors: The html5ever Project Developers
- Copyright:
  - Copyright (c) 2014 The html5ever Project Developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### markup5ever_rcdom 0.3.0

- License: MIT OR Apache-2.0
- Ships in: macOS app, Windows app, Linux app, web UI
- Authors: The html5ever Project Developers
- Copyright:
  - Copyright (c) 2014 The html5ever Project Developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### matchers 0.2.0

- License: MIT
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Eliza Weisman \<eliza@buoyant.io\>
- Copyright:
  - Copyright (c) 2019 Eliza Weisman
- Texts: [Text 63](#text-63-mit-license) (`LICENSE`)

### matchit 0.8.4

- License: MIT AND BSD-3-Clause
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Ibraheem Ahmed \<ibraheem@ibraheem.ca\>
- Copyright:
  - Copyright (c) 2022 Ibraheem Ahmed
  - Copyright (c) 2013, Julien Schmidt
- Texts: [Text 16](#text-16-bsd-3-clause-license) (`LICENSE.httprouter`), [Text 66](#text-66-mit-license) (`LICENSE`)

### maybe-owned 0.3.4

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Philipp korber \<philippkorber@gmail.com\>, darkstalker \<slayerbeast@gmail.com\>, daboross \<daboross@daboross.net\>, Zac Burns (That3Percent) \<that3percent@gmail.com\>
- Copyright:
  - Copyright 2016 Philipp Korber
  - Copyright (c) 2016 Philipp Korber
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### memchr 2.8.3

- License: Unlicense OR MIT
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Authors: Andrew Gallant \<jamslam@gmail.com\>, bluss
- Copyright:
  - Copyright (c) 2015 Andrew Gallant
- Texts: [Text 25](#text-25-copying-of-aho-corasick) (`COPYING`), [Text 64](#text-64-mit-license) (`LICENSE-MIT`), [Text 108](#text-108-the-unlicense) (`UNLICENSE`)

### memmap2 0.9.12

- License: MIT OR Apache-2.0
- Ships in: macOS app, Windows app, Linux app
- Authors: Dan Burkert \<dan@danburkert.com\>, Yevhenii Reizner \<razrfalcon@gmail.com\>, The Contributors
- Copyright:
  - Copyright \[2015\] \[Dan Burkert\]
  - Copyright (c) 2020 Yevhenii Reizner
  - Copyright (c) 2015 Dan Burkert
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### memoffset 0.9.1

- License: MIT
- Ships in: Linux app
- Authors: Gilad Naaman \<gilad.naaman@gmail.com\>
- Copyright:
  - Copyright (c) 2017 Gilad Naaman
- Texts: [Text 63](#text-63-mit-license) (`LICENSE`)

### mime 0.3.18

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Sean McArthur \<sean@seanmonstar.com\>
- Copyright:
  - Copyright (c) 2014 Sean McArthur
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### mime_guess 2.0.5

- License: MIT
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Austin Bonander \<austin.bonander@gmail.com\>
- Copyright:
  - Copyright (c) 2015 Austin Bonander
- Texts: [Text 64](#text-64-mit-license) (`LICENSE`)

### miniz_oxide 0.8.9

- License: MIT OR Zlib OR Apache-2.0
- Ships in: macOS app, Windows app, Linux app
- Authors: Frommi \<daniil.liferenko@gmail.com\>, oyvindln \<oyvindln@users.noreply.github.com\>, Rich Geldreich richgel99@gmail.com
- Copyright:
  - Copyright 2013-2014 RAD Game Tools and Valve Software
  - Copyright 2010-2014 Rich Geldreich and Tenacious Software LLC
  - Copyright (c) 2017 Frommi
  - Copyright (c) 2017-2024 oyvindln
  - Copyright (c) 2020 Frommi
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE.md`), [Text 66](#text-66-mit-license) (`LICENSE`), [Text 66](#text-66-mit-license) (`LICENSE-MIT.md`), [Text 112](#text-112-zlib-license) (`LICENSE-ZLIB.md`)

### miniz_oxide 0.9.1

- License: MIT OR Zlib OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Authors: Frommi \<daniil.liferenko@gmail.com\>, oyvindln \<oyvindln@users.noreply.github.com\>, Rich Geldreich richgel99@gmail.com
- Copyright:
  - Copyright 2013-2014 RAD Game Tools and Valve Software
  - Copyright 2010-2014 Rich Geldreich and Tenacious Software LLC
  - Copyright (c) 2017 Frommi
  - Copyright (c) 2017-2024 oyvindln
  - Copyright (c) 2020 Frommi
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE.md`), [Text 66](#text-66-mit-license) (`LICENSE`), [Text 66](#text-66-mit-license) (`LICENSE-MIT.md`), [Text 112](#text-112-zlib-license) (`LICENSE-ZLIB.md`)

### mio 1.2.5

- License: MIT
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Carl Lerche \<me@carllerche.com\>, Thomas de Zeeuw \<thomasdezeeuw@gmail.com\>, Tokio Contributors \<team@tokio.rs\>
- Copyright:
  - Copyright (c) 2014 Carl Lerche and other MIO contributors
- Texts: [Text 63](#text-63-mit-license) (`LICENSE`)

### moxcms 0.8.1

- License: BSD-3-Clause OR Apache-2.0
- Ships in: Windows app, Linux app
- Authors: Radzivon Bartoshyk
- Copyright:
  - Copyright 2024 Radzivon Bartoshyk
  - Copyright (c) Radzivon Bartoshyk. All rights reserved.
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE.md`), [Text 15](#text-15-bsd-3-clause-license) (`LICENSE.md`)

### muldiv 1.0.1

- License: MIT
- Ships in: Linux app
- Authors: Sebastian Dröge \<sebastian@centricular.com\>
- Copyright:
  - Copyright (c) 2017 Sebastian Dröge \<sebastian@centricular.com\>.
- Texts: [Text 64](#text-64-mit-license) (`LICENSE`)

### multer 3.1.0

- License: MIT
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Rousan Ali \<hello@rousan.io\>
- Copyright:
  - Copyright (c) 2020 Rousan Ali
- Texts: [Text 66](#text-66-mit-license) (`LICENSE`)

### naga 29.0.4

- License: MIT OR Apache-2.0
- Ships in: macOS app, Windows app, Linux app, web UI
- Authors: gfx-rs developers
- Copyright:
  - Copyright (c) 2025 The gfx-rs developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE.APACHE`), [Text 66](#text-66-mit-license) (`LICENSE.MIT`)

### new_debug_unreachable 1.0.6

- License: MIT
- Ships in: macOS app, Windows app, Linux app, web UI
- Authors: Matt Brubeck \<mbrubeck@limpet.net\>, Jonathan Reem \<jonathan.reem@gmail.com\>
- Copyright:
  - Copyright (c) 2015 Jonathan Reem
- Texts: [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### nix 0.31.4

- License: MIT
- Ships in: Docker image, macOS app, Linux app
- Copyright:
  - Copyright (c) 2015 Carl Lerche + nix-rust Authors
- Texts: [Text 64](#text-64-mit-license) (`LICENSE`)

### nix 0.32.0

- License: MIT
- Ships in: macOS app
- Copyright:
  - Copyright (c) 2015 Carl Lerche + nix-rust Authors
- Texts: [Text 64](#text-64-mit-license) (`LICENSE`)

### nsh-base 0.6.1

- License: Apache-2.0
- Ships in: macOS app, Windows app, Linux app, web UI
- Copyright:
  - Copyright (c) 2009-2010 Design Science, Inc.
  - Copyright (c) 2014-2018 Khan Academy
  - Copyright (c) 2017-2019 Miles Johnson
  - Copyright © 1991-2026 Unicode, Inc.
  - Copyright 2026 Longbridge \<https://longbridge.com\>
- Texts: [Text 4](#text-4-apache-license-20) (`nsh-LICENSE-APACHE`), [Text 95](#text-95-sil-open-font-license-11) (`fonts/katex.LICENSE.txt`), [Text 107](#text-107-several-licenses-unicode-license-v3-mit-license) (`src/emoji_picker/emoji.LICENSE.txt`)

### nsh-core 0.6.1

- License: Apache-2.0
- Ships in: macOS app, Windows app, Linux app, web UI
- Copyright:
  - Copyright 2026 Longbridge \<https://longbridge.com\>
- Texts: [Text 4](#text-4-apache-license-20) (`nsh-LICENSE-APACHE`)

### nsh-engine 0.6.1

- License: Apache-2.0
- Ships in: macOS app, Windows app, Linux app, web UI
- Copyright:
  - Copyright 2026 Longbridge \<https://longbridge.com\>
- Texts: [Text 4](#text-4-apache-license-20) (`nsh-LICENSE-APACHE`)

### nsh-linux-app 0.6.1

- License: Apache-2.0
- Ships in: Linux app
- Copyright:
  - Copyright 2026 Longbridge \<https://longbridge.com\>
- Texts: [Text 4](#text-4-apache-license-20) (`nsh-LICENSE-APACHE`)

### nsh-macos-app 0.6.1

- License: Apache-2.0
- Ships in: macOS app
- Copyright:
  - Copyright 2026 Longbridge \<https://longbridge.com\>
- Texts: [Text 4](#text-4-apache-license-20) (`nsh-LICENSE-APACHE`)

### nsh-platform-apple 0.6.1

- License: Apache-2.0
- Ships in: macOS app
- Copyright:
  - Copyright 2026 Longbridge \<https://longbridge.com\>
- Texts: [Text 4](#text-4-apache-license-20) (`nsh-LICENSE-APACHE`)

### nsh-platform-linux 0.6.1

- License: Apache-2.0
- Ships in: Linux app
- Copyright:
  - Copyright 2026 Longbridge \<https://longbridge.com\>
- Texts: [Text 4](#text-4-apache-license-20) (`nsh-LICENSE-APACHE`)

### nsh-platform-macos 0.6.1

- License: Apache-2.0
- Ships in: macOS app
- Copyright:
  - Copyright 2026 Longbridge \<https://longbridge.com\>
- Texts: [Text 4](#text-4-apache-license-20) (`nsh-LICENSE-APACHE`)

### nsh-platform-web 0.6.1

- License: Apache-2.0
- Ships in: web UI
- Copyright:
  - Copyright (c) 2014 Jameson Little
  - Copyright 2008 Fair Oaks Labs, Inc.
  - Copyright (c) Feross Aboukhadijeh, and other contributors.
  - Copyright (c) 2013 James Halliday
  - Copyright 2026 Longbridge \<https://longbridge.com\>
- Texts: [Text 4](#text-4-apache-license-20) (`nsh-LICENSE-APACHE`), [Text 66](#text-66-mit-license) (`third_party/browser-path/LICENSE`), [Text 104](#text-104-several-licenses-bsd-3-clause-license-mit-license) (`third_party/browser-buffer/LICENSES.txt`), [Text 105](#text-105-several-licenses-bsd-3-clause-license-mit-license) (`web/browser/LICENSES.txt`)

### nsh-platform-windows 0.6.1

- License: Apache-2.0
- Ships in: Windows app
- Copyright:
  - Copyright 2026 Longbridge \<https://longbridge.com\>
- Texts: [Text 4](#text-4-apache-license-20) (`nsh-LICENSE-APACHE`)

### nsh-updater 0.6.1

- License: Apache-2.0
- Ships in: macOS app, Windows app, Linux app
- Copyright:
  - Copyright 2026 Longbridge \<https://longbridge.com\>
- Texts: [Text 4](#text-4-apache-license-20) (`nsh-LICENSE-APACHE`)

### nsh-windows-app 0.6.1

- License: Apache-2.0
- Ships in: Windows app
- Copyright:
  - Copyright 2026 Longbridge \<https://longbridge.com\>
- Texts: [Text 4](#text-4-apache-license-20) (`nsh-LICENSE-APACHE`)

### nu-ansi-term 0.50.3

- License: MIT
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: ogham@bsago.me, Ryan Scheel (Havvy) \<ryan.havvy@gmail.com\>, Josh Triplett \<josh@joshtriplett.org\>, The Nushell Project Developers
- Copyright:
  - Copyright (c) 2014 Benjamin Sago
  - Copyright (c) 2021-2022 The Nushell Project Developers
- Texts: [Text 64](#text-64-mit-license) (`LICENSE`)

### num 0.4.3

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: The Rust Project Developers
- Copyright:
  - Copyright (c) 2014 The Rust Project Developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### num-bigint 0.4.8

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: The Rust Project Developers
- Copyright:
  - Copyright (c) 2014 The Rust Project Developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### num-complex 0.4.6

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: The Rust Project Developers
- Copyright:
  - Copyright (c) 2014 The Rust Project Developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### num-integer 0.1.47

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: The Rust Project Developers
- Copyright:
  - Copyright (c) 2014 The Rust Project Developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### num-iter 0.1.46

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: The Rust Project Developers
- Copyright:
  - Copyright (c) 2014 The Rust Project Developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### num-rational 0.4.2

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: The Rust Project Developers
- Copyright:
  - Copyright (c) 2014 The Rust Project Developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### num-traits 0.2.19

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Authors: The Rust Project Developers
- Copyright:
  - Copyright (c) 2014 The Rust Project Developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### objc2 0.6.5

- License: MIT
- Ships in: macOS app
- Authors: Mads Marquart \<mads@marquart.dk\>
- Copyright:
  - Copyright (c) Mads Marquart \<mads@marquart.dk\>
- Texts: [Text 62](#text-62-licensemd-of-block2) (`LICENSE.md`), [Text 66](#text-66-mit-license) (`standard MIT text`)

### objc2-app-kit 0.3.2

- License: Zlib OR Apache-2.0 OR MIT
- Ships in: macOS app
- Copyright:
  - Copyright (c) the authors of github.com/madsmtm/objc2
- Texts: [Text 62](#text-62-licensemd-of-block2) (`LICENSE.md`), [Text 66](#text-66-mit-license) (`standard MIT text`)

### objc2-core-foundation 0.3.2

- License: Zlib OR Apache-2.0 OR MIT
- Ships in: macOS app
- Copyright:
  - Copyright (c) the authors of github.com/madsmtm/objc2
- Texts: [Text 62](#text-62-licensemd-of-block2) (`LICENSE.md`), [Text 66](#text-66-mit-license) (`standard MIT text`)

### objc2-core-graphics 0.3.2

- License: Zlib OR Apache-2.0 OR MIT
- Ships in: macOS app
- Copyright:
  - Copyright (c) the authors of github.com/madsmtm/objc2
- Texts: [Text 62](#text-62-licensemd-of-block2) (`LICENSE.md`), [Text 66](#text-66-mit-license) (`standard MIT text`)

### objc2-core-text 0.3.2

- License: Zlib OR Apache-2.0 OR MIT
- Ships in: macOS app
- Copyright:
  - Copyright (c) the authors of github.com/madsmtm/objc2
- Texts: [Text 62](#text-62-licensemd-of-block2) (`LICENSE.md`), [Text 66](#text-66-mit-license) (`standard MIT text`)

### objc2-encode 4.1.0

- License: MIT
- Ships in: macOS app
- Authors: Mads Marquart \<mads@marquart.dk\>
- Copyright:
  - Copyright (c) Mads Marquart \<mads@marquart.dk\>
- Texts: [Text 62](#text-62-licensemd-of-block2) (`LICENSE.md`), [Text 66](#text-66-mit-license) (`standard MIT text`)

### objc2-foundation 0.3.2

- License: MIT
- Ships in: macOS app
- Copyright:
  - Copyright (c) the authors of github.com/madsmtm/objc2
- Texts: [Text 62](#text-62-licensemd-of-block2) (`LICENSE.md`), [Text 66](#text-66-mit-license) (`standard MIT text`)

### objc2-image-io 0.3.2

- License: Zlib OR Apache-2.0 OR MIT
- Ships in: macOS app
- Copyright:
  - Copyright (c) the authors of github.com/madsmtm/objc2
- Texts: [Text 62](#text-62-licensemd-of-block2) (`LICENSE.md`), [Text 66](#text-66-mit-license) (`standard MIT text`)

### objc2-io-kit 0.3.2

- License: Zlib OR Apache-2.0 OR MIT
- Ships in: macOS app
- Copyright:
  - Copyright (c) the authors of github.com/madsmtm/objc2
- Texts: [Text 62](#text-62-licensemd-of-block2) (`LICENSE.md`), [Text 66](#text-66-mit-license) (`standard MIT text`)

### objc2-io-surface 0.3.2

- License: Zlib OR Apache-2.0 OR MIT
- Ships in: macOS app
- Copyright:
  - Copyright (c) the authors of github.com/madsmtm/objc2
- Texts: [Text 62](#text-62-licensemd-of-block2) (`LICENSE.md`), [Text 66](#text-66-mit-license) (`standard MIT text`)

### objc2-metal 0.3.2

- License: Zlib OR Apache-2.0 OR MIT
- Ships in: macOS app
- Copyright:
  - Copyright (c) the authors of github.com/madsmtm/objc2
- Texts: [Text 62](#text-62-licensemd-of-block2) (`LICENSE.md`), [Text 66](#text-66-mit-license) (`standard MIT text`)

### objc2-quartz-core 0.3.2

- License: Zlib OR Apache-2.0 OR MIT
- Ships in: macOS app
- Copyright:
  - Copyright (c) the authors of github.com/madsmtm/objc2
- Texts: [Text 62](#text-62-licensemd-of-block2) (`LICENSE.md`), [Text 66](#text-66-mit-license) (`standard MIT text`)

### once_cell 1.21.4

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Authors: Aleksey Kladov \<aleksey.kladov@gmail.com\>
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### once_cell_polyfill 1.70.2

- License: MIT OR Apache-2.0
- Ships in: Windows app
- Copyright:
  - Copyright (c) Individual contributors
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### onig 6.5.3

- License: MIT
- Ships in: macOS app, Windows app, Linux app
- Authors: Will Speak \<will@willspeak.me\>, Ivan Ivashchenko \<defuz@me.com\>
- Copyright:
  - Copyright (c) 2015 Will Speak \<will@willspeak.me\>, Ivan Ivashchenko
- Texts: [Text 75](#text-75-mit-license) (`LICENSE.md`)

### onig_sys 69.9.3

- License: MIT
- Ships in: macOS app, Windows app, Linux app
- Authors: Will Speak \<will@willspeak.me\>, Ivan Ivashchenko \<defuz@me.com\>
- Copyright:
  - Copyright (c) 2015 Will Speak \<will@willspeak.me\>, Ivan Ivashchenko
  - Copyright (c) 2002-2021 K.Kosako \<kkosako0@gmail.com\>
- Texts: [Text 6](#text-6-bsd-2-clause-license) (`oniguruma/COPYING`), [Text 76](#text-76-mit-license) (`LICENSE.md`)

### openssl-probe 0.2.2

- License: MIT OR Apache-2.0
- Ships in: Docker image, Linux app
- Authors: Alex Crichton \<alex@alexcrichton.com\>
- Copyright:
  - Copyright (c) 2014 Alex Crichton
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### option-ext 0.2.0

- License: MPL-2.0
- Ships in: macOS app, Windows app, Linux app
- Source: <https://crates.io/crates/option-ext/0.2.0>
- Authors: Simon Ochsenreither \<simon@ochsenreither.de\>
- Note: Source code: https://static.crates.io/crates/option-ext/option-ext-0.2.0.crate (the package as published), listed at https://crates.io/crates/option-ext/0.2.0.
- Texts: [Text 88](#text-88-mozilla-public-license-20) (`LICENSE.txt`)

### option-operations 0.6.1

- License: MIT/Apache-2.0
- Ships in: Linux app
- Authors: François Laignel \<fengalin@free.fr\>
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### ordered-float 2.10.1

- License: MIT
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Jonathan Reem \<jonathan.reem@gmail.com\>, Matt Brubeck \<mbrubeck@limpet.net\>
- Copyright:
  - Copyright (c) 2015 Jonathan Reem
- Texts: [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### ordered-float 5.5.1

- License: MIT
- Ships in: macOS app, Windows app, Linux app, web UI
- Authors: Jonathan Reem \<jonathan.reem@gmail.com\>, Matt Brubeck \<mbrubeck@limpet.net\>
- Copyright:
  - Copyright (c) 2015 Jonathan Reem
- Texts: [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### pango 0.22.9

- License: MIT
- Ships in: Linux app
- Authors: The gtk-rs Project Developers
- Texts: [Text 30](#text-30-copyright-of-cairo-rs) (`COPYRIGHT`), [Text 63](#text-63-mit-license) (`LICENSE`)

### pango-sys 0.22.11

- License: MIT
- Ships in: Linux app
- Authors: The gtk-rs Project Developers
- Texts: [Text 63](#text-63-mit-license) (`LICENSE`)

### pangocairo 0.22.9

- License: MIT
- Ships in: Linux app
- Authors: The gtk-rs Project Developers
- Texts: [Text 30](#text-30-copyright-of-cairo-rs) (`COPYRIGHT`), [Text 63](#text-63-mit-license) (`LICENSE`)

### pangocairo-sys 0.22.9

- License: MIT
- Ships in: Linux app
- Authors: The gtk-rs Project Developers
- Texts: [Text 63](#text-63-mit-license) (`LICENSE`)

### parking 2.2.1

- License: Apache-2.0 OR MIT
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Stjepan Glavina \<stjepang@gmail.com\>, The Rust Project Developers
- Copyright:
  - Copyright 2014-2020 The Rust Project Developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 61](#text-61-license-third-party-of-parking) (`LICENSE-THIRD-PARTY`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### parking_lot 0.12.5

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Authors: Amanieu d'Antras \<amanieu@gmail.com\>
- Copyright:
  - Copyright (c) 2016 The Rust Project Developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### parking_lot_core 0.9.12

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Authors: Amanieu d'Antras \<amanieu@gmail.com\>
- Copyright:
  - Copyright (c) 2016 The Rust Project Developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### parquet 54.3.1

- License: Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Apache Arrow \<dev@arrow.apache.org\>
- Copyright:
  - Copyright 2016-2019 The Apache Software Foundation
  - Copyright (C) 2015 Dato, Inc.
  - Copyright (c) 2009 Carnegie Mellon University.
  - Copyright (c) 2009 Google Inc. All rights reserved.
  - Copyright https://code.google.com/p/mman-win32/
  - Copyright (c) 2011 The LevelDB Authors. All rights reserved.
  - Copyright 2001-2009 Kitware, Inc.
  - Copyright 2012-2014 Continuum Analytics, Inc.
  - Copyright (c) 2013-2016, Matt Terry and Matthew Brett; all rights reserved.
  - Copyright (c) 2015 Cloudera, Inc.
  - Copyright (C) 2017-2018 Dremio Corporation
  - Copyright (C) 2007 The Guava Authors
  - Copyright 2000-2019 Kitware, Inc. and Contributors
  - Copyright 2016 The Apache Software Foundation
  - Copyright 2013-2019 The Apache Software Foundation
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE.txt`), [Text 90](#text-90-notice-of-arrow-array) (`NOTICE.txt`)

### percent-encoding 2.3.2

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Authors: The rust-url developers
- Copyright:
  - Copyright (c) 2013-2025 The rust-url developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### phf 0.11.3

- License: MIT
- Ships in: macOS app, Windows app, Linux app, web UI
- Authors: Steven Fackler \<sfackler@gmail.com\>
- Copyright:
  - Copyright (c) 2014-2022 Steven Fackler, Yuki Okushi
- Texts: [Text 64](#text-64-mit-license) (`LICENSE`)

### phf 0.13.1

- License: MIT
- Ships in: macOS app, Windows app, Linux app, web UI
- Authors: Steven Fackler \<sfackler@gmail.com\>
- Copyright:
  - Copyright (c) 2014-2022 Steven Fackler, Yuki Okushi
- Texts: [Text 64](#text-64-mit-license) (`LICENSE`)

### phf_shared 0.11.3

- License: MIT
- Ships in: macOS app, Windows app, Linux app, web UI
- Authors: Steven Fackler \<sfackler@gmail.com\>
- Copyright:
  - Copyright (c) 2014-2022 Steven Fackler, Yuki Okushi
- Texts: [Text 64](#text-64-mit-license) (`LICENSE`)

### phf_shared 0.13.1

- License: MIT
- Ships in: macOS app, Windows app, Linux app, web UI
- Authors: Steven Fackler \<sfackler@gmail.com\>
- Copyright:
  - Copyright (c) 2014-2022 Steven Fackler, Yuki Okushi
- Texts: [Text 64](#text-64-mit-license) (`LICENSE`)

### pico-args 0.5.0

- License: MIT
- Ships in: macOS app, Windows app, Linux app
- Authors: Yevhenii Reizner \<razrfalcon@gmail.com\>
- Copyright:
  - Copyright (c) 2019 Yevhenii Reizner
- Texts: [Text 63](#text-63-mit-license) (`LICENSE`)

### pin-project-lite 0.2.17

- License: Apache-2.0 OR MIT
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### png 0.17.16

- License: MIT OR Apache-2.0
- Ships in: macOS app, Windows app, Linux app
- Authors: The image-rs Developers
- Copyright:
  - Copyright (c) 2015 nwin
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### png 0.18.1

- License: MIT OR Apache-2.0
- Ships in: Windows app, Linux app
- Authors: The image-rs Developers
- Copyright:
  - Copyright (c) 2015 nwin
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### pollster 0.4.0

- License: Apache-2.0/MIT
- Ships in: macOS app, Windows app, Linux app
- Authors: Joshua Barretto \<joshua.s.barretto@gmail.com\>
- Copyright:
  - Copyright (c) 2020-2021 Joshua Barretto
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### polycool 0.4.0

- License: MIT OR Apache-2.0
- Ships in: macOS app, Windows app, Linux app
- Copyright:
  - Copyright (c) 2018 Raph Levien
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### potential_utf 0.1.6

- License: Unicode-3.0
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Authors: The ICU4X Project Developers
- Copyright:
  - Copyright © 2020-2024 Unicode, Inc.
- Texts: [Text 109](#text-109-unicode-license-v3) (`LICENSE`)

### ppv-lite86 0.2.21

- License: MIT OR Apache-2.0
- Ships in: macOS app, Windows app, Linux app
- Authors: The CryptoCorrosion Contributors
- Copyright:
  - Copyright 2019 The CryptoCorrosion Contributors
  - Copyright (c) 2019 The CryptoCorrosion Contributors
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### precomputed-hash 0.1.1

- License: MIT
- Ships in: macOS app, Windows app, Linux app, web UI
- Authors: Emilio Cobos Álvarez \<emilio@crisal.io\>
- Copyright:
  - Copyright (c) 2017 Emilio Cobos Álvarez
- Texts: [Text 66](#text-66-mit-license) (`LICENSE`)

### presser 0.3.1

- License: MIT OR Apache-2.0
- Ships in: Windows app, Linux app
- Authors: Embark \<opensource@embark-studios.com\>, Gray Olson \<gray@grayolson.com
- Copyright:
  - Copyright (c) 2019 Embark Studios
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### process-wrap 10.0.1

- License: Apache-2.0 OR MIT
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Félix Saparelli \<felix@passcod.name\>
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 39](#text-39-copyright-of-process-wrap) (`COPYRIGHT`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### profiling 1.0.18

- License: MIT OR Apache-2.0
- Ships in: macOS app, Windows app, Linux app
- Authors: Philip Degarmo \<aclysma@gmail.com\>
- Copyright:
  - Copyright (c) 2020 Philip Degarmo and other contributors
- Texts: [Text 66](#text-66-mit-license) (`LICENSE-MIT`)

### pxfm 0.1.30

- License: BSD-3-Clause OR Apache-2.0
- Ships in: Windows app, Linux app
- Authors: Radzivon Bartoshyk
- Copyright:
  - Copyright 2024 Radzivon Bartoshyk
  - Copyright (c) Radzivon Bartoshyk. All rights reserved.
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE.md`), [Text 15](#text-15-bsd-3-clause-license) (`LICENSE.md`)

### quick-error 2.0.1

- License: MIT/Apache-2.0
- Ships in: macOS app, Windows app, Linux app
- Authors: Paul Colomiets \<paul@colomiets.name\>, Colin Kiegel \<kiegel@gmx.de\>
- Copyright:
  - Copyright (c) 2015 The quick-error Developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### rand 0.10.4

- License: MIT OR Apache-2.0
- Ships in: Docker image
- Authors: The Rand Project Developers, The Rust Project Developers
- Copyright:
  - Copyright 2018 Developers of the Rand project
  - Copyright (c) 2014 The Rust Project Developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 40](#text-40-copyright-of-rand) (`COPYRIGHT`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### rand 0.9.5

- License: MIT OR Apache-2.0
- Ships in: macOS app, Windows app, Linux app
- Authors: The Rand Project Developers, The Rust Project Developers
- Copyright:
  - Copyright 2018 Developers of the Rand project
  - Copyright (c) 2014 The Rust Project Developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 40](#text-40-copyright-of-rand) (`COPYRIGHT`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### rand_chacha 0.9.0

- License: MIT OR Apache-2.0
- Ships in: macOS app, Windows app, Linux app
- Authors: The Rand Project Developers, The Rust Project Developers, The CryptoCorrosion Contributors
- Copyright:
  - Copyright 2018 Developers of the Rand project
  - Copyright (c) 2014 The Rust Project Developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 40](#text-40-copyright-of-rand) (`COPYRIGHT`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### rand_core 0.10.1

- License: MIT OR Apache-2.0
- Ships in: Docker image
- Authors: The Rand Project Developers
- Copyright:
  - Copyright (c) 2018-2026 The Rand Project Developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 41](#text-41-copyright-of-rand_core) (`COPYRIGHT`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### rand_core 0.9.5

- License: MIT OR Apache-2.0
- Ships in: macOS app, Windows app, Linux app
- Authors: The Rand Project Developers, The Rust Project Developers
- Copyright:
  - Copyright 2018 Developers of the Rand project
  - Copyright (c) 2014 The Rust Project Developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 40](#text-40-copyright-of-rand) (`COPYRIGHT`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### range-alloc 0.1.5

- License: MIT OR Apache-2.0
- Ships in: Windows app
- Authors: the gfx-rs Developers
- Copyright:
  - Copyright (c) 2023 The gfx-rs developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE.APACHE`), [Text 66](#text-66-mit-license) (`LICENSE.MIT`)

### ratex-font 0.1.16

- License: MIT
- Ships in: macOS app, Windows app, Linux app, web UI
- Copyright:
  - Copyright (c) erweixin
- Texts: [Text 77](#text-77-mit-license) (`LICENSE`)

### ratex-layout 0.1.16

- License: MIT
- Ships in: macOS app, Windows app, Linux app, web UI
- Copyright:
  - Copyright (c) erweixin
- Texts: [Text 77](#text-77-mit-license) (`LICENSE`)

### ratex-lexer 0.1.16

- License: MIT
- Ships in: macOS app, Windows app, Linux app, web UI
- Copyright:
  - Copyright (c) erweixin
- Texts: [Text 77](#text-77-mit-license) (`LICENSE`)

### ratex-parser 0.1.16

- License: MIT
- Ships in: macOS app, Windows app, Linux app, web UI
- Copyright:
  - Copyright (c) erweixin
- Texts: [Text 77](#text-77-mit-license) (`LICENSE`)

### ratex-types 0.1.16

- License: MIT
- Ships in: macOS app, Windows app, Linux app, web UI
- Copyright:
  - Copyright (c) erweixin
- Texts: [Text 77](#text-77-mit-license) (`LICENSE`)

### raw-window-handle 0.6.2

- License: MIT OR Apache-2.0 OR Zlib
- Ships in: macOS app, Windows app, Linux app
- Authors: Osspial \<osspial@gmail.com\>
- Copyright:
  - Copyright (c) 2019 Osspial
  - Copyright (c) 2020 Osspial
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE.md`), [Text 66](#text-66-mit-license) (`LICENSE-MIT.md`), [Text 112](#text-112-zlib-license) (`LICENSE-ZLIB.md`)

### raw-window-metal 1.1.0

- License: MIT OR Apache-2.0
- Ships in: macOS app
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### ref-cast 1.0.27

- License: MIT OR Apache-2.0
- Ships in: Docker image
- Authors: David Tolnay \<dtolnay@gmail.com\>
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### regex 1.13.1

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Authors: The Rust Project Developers, Andrew Gallant \<jamslam@gmail.com\>
- Copyright:
  - Copyright (c) 2014 The Rust Project Developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### regex-automata 0.4.18

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Authors: The Rust Project Developers, Andrew Gallant \<jamslam@gmail.com\>
- Copyright:
  - Copyright (c) 2014 The Rust Project Developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### regex-lite 0.1.9

- License: MIT OR Apache-2.0
- Ships in: macOS app, Windows app, Linux app, web UI
- Authors: The Rust Project Developers, Andrew Gallant \<jamslam@gmail.com\>
- Copyright:
  - Copyright (c) 2014 The Rust Project Developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### regex-syntax 0.8.11

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Authors: The Rust Project Developers, Andrew Gallant \<jamslam@gmail.com\>
- Copyright:
  - Copyright (c) 2014 The Rust Project Developers
  - Copyright © 1991-2018 Unicode, Inc. All rights reserved.
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`), [Text 110](#text-110-unicode-license-v3) (`src/unicode_tables/LICENSE-UNICODE`)

### relative-path 2.0.3

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: John-John Tedro \<udoprog@tedro.se\>
- Copyright:
  - Copyright (c) 2014 The Rust Project Developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### renderdoc-sys 1.1.0

- License: MIT OR Apache-2.0
- Ships in: Windows app, Linux app
- Authors: Eyal Kalderon \<ebkalderon@gmail.com\>
- Copyright:
  - Copyright (c) 2022 Eyal Kalderon
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### reqwest 0.13.5

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Sean McArthur \<sean@seanmonstar.com\>
- Copyright:
  - Copyright 2016 Sean McArthur
  - Copyright (c) 2016-2026 Sean McArthur
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### resvg 0.46.0

- License: Apache-2.0 OR MIT
- Ships in: macOS app, Windows app, Linux app
- Copyright:
  - Copyright 2017 the Resvg Authors
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### rgb 0.8.53

- License: MIT
- Ships in: macOS app, Windows app, Linux app
- Authors: Kornel Lesiński \<kornel@geekhood.net\>, James Forster \<james.forsterer@gmail.com\>
- Copyright:
  - Copyright (c) 2019 Kornel
- Texts: [Text 66](#text-66-mit-license) (`LICENSE`)

### ring 0.17.14

- License: Apache-2.0 AND ISC
- Ships in: macOS app, Windows app, Linux app
- Copyright:
  - Copyright (c) 2009 The Go Authors. All rights reserved.
  - Copyright 2015 The Chromium Authors. All rights reserved.
  - Copyright 2015-2025 Brian Smith.
  - Copyright 2015-2020 the fiat-crypto authors (see the AUTHORS file)
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-BoringSSL`), [Text 1](#text-1-apache-license-20) (`src/polyfill/once_cell/LICENSE-APACHE`), [Text 51](#text-51-isc-license) (`LICENSE-other-bits`), [Text 55](#text-55-license-of-ring) (`LICENSE`), [Text 56](#text-56-license-of-ring) (`third_party/fiat/LICENSE`), [Text 78](#text-78-mit-license) (`src/polyfill/once_cell/LICENSE-MIT`)

### rmcp 3.11.0

- License: Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Copyright:
  - Copyright (c) 2024-2025 Model Context Protocol a Series of LF Projects, LLC.
- Texts: [Text 103](#text-103-several-licenses-apache-license-20-mit-license) (`LICENSE`)

### ropey 1.6.1

- License: MIT
- Ships in: macOS app, Windows app, Linux app, web UI
- Authors: Nathan Vegdahl \<cessen@cessen.com\>
- Copyright:
  - Copyright (c) 2017 Nathan Vegdahl
- Texts: [Text 63](#text-63-mit-license) (`LICENSE.md`)

### roxmltree 0.20.0

- License: MIT OR Apache-2.0
- Ships in: Linux app
- Authors: Yevhenii Reizner \<razrfalcon@gmail.com\>
- Copyright:
  - Copyright (c) 2018 Yevhenii Reizner
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 64](#text-64-mit-license) (`LICENSE-MIT`)

### roxmltree 0.21.2

- License: MIT OR Apache-2.0
- Ships in: macOS app, Windows app, Linux app
- Authors: Yevhenii Reizner \<razrfalcon@gmail.com\>
- Copyright:
  - Copyright (c) 2018 Yevhenii Reizner
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 64](#text-64-mit-license) (`LICENSE-MIT`)

### rquickjs 0.14.0

- License: MIT
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Mees Delzenne \<mees.delzenne@gmail.com\>, K. \<kayo@illumium.org\>
- Copyright:
  - Copyright (c) 2020 Mees Delzenne
  - Copyright (c) 2025 Rquickjs Contributors
- Texts: [Text 66](#text-66-mit-license) (`LICENSE`)

### rquickjs-core 0.14.0

- License: MIT
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Mees Delzenne \<mees.delzenne@gmail.com\>, K. \<kayo@illumium.org\>
- Copyright:
  - Copyright (c) 2020 Mees Delzenne
  - Copyright (c) 2025 Rquickjs Contributors
- Texts: [Text 66](#text-66-mit-license) (`LICENSE`)

### rquickjs-sys 0.14.0

- License: MIT
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Mees Delzenne \<mees.delzenne@gmail.com\>
- Copyright:
  - Copyright (c) 2017-2026 Fabrice Bellard
  - Copyright (c) 2017-2024 Charlie Gordon
  - Copyright (c) 2023-2026 Ben Noordhuis
  - Copyright (c) 2023-2026 Saúl Ibarra Corretgé
  - Copyright (c) 2020 Mees Delzenne
  - Copyright (c) 2025 Rquickjs Contributors
- Texts: [Text 64](#text-64-mit-license) (`quickjs/LICENSE`), [Text 66](#text-66-mit-license) (`LICENSE`)

### rust-embed 8.14.0

- License: MIT
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: pyrossh
- Copyright:
  - Copyright (c) 2018 pyros2097
- Texts: [Text 64](#text-64-mit-license) (`LICENSE`)

### rust-embed-utils 8.14.0

- License: MIT
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: pyrossh
- Copyright:
  - Copyright (c) 2018 pyros2097
- Texts: [Text 64](#text-64-mit-license) (`LICENSE`)

### rust-i18n 4.2.4

- License: MIT
- Ships in: macOS app, Windows app, Linux app, web UI
- Authors: Jason Lee \<huacnlee@gmail.com\>
- Copyright:
  - Copyright (c) 2021 Longbridge
- Texts: [Text 66](#text-66-mit-license) (`LICENSE`)

### rust-i18n-support 4.2.4

- License: MIT
- Ships in: macOS app, Windows app, Linux app, web UI
- Copyright:
  - Copyright (c) 2021 Longbridge
- Texts: [Text 66](#text-66-mit-license) (`LICENSE`)

### rustc-hash 1.1.0

- License: Apache-2.0/MIT
- Ships in: macOS app, Windows app, Linux app, web UI
- Authors: The Rust Project Developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### rustc-hash 2.1.3

- License: Apache-2.0 OR MIT
- Ships in: macOS app, Windows app, Linux app, web UI
- Authors: The Rust Project Developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### rustix 1.1.6

- License: Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT
- Ships in: Docker image, macOS app, Linux app
- Authors: Dan Gohman \<dev@sunfishcode.online\>, Jakub Konka \<kubkon@jakubkonka.com\>
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 1](#text-1-apache-license-20) (`LICENSE-Apache-2.0_WITH_LLVM-exception`), [Text 42](#text-42-copyright-of-rustix) (`COPYRIGHT`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### rustix-linux-procfs 0.1.1

- License: Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT
- Ships in: Docker image, Linux app
- Authors: Dan Gohman \<dev@sunfishcode.online\>
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 1](#text-1-apache-license-20) (`LICENSE-Apache-2.0_WITH_LLVM-exception`), [Text 43](#text-43-copyright-of-rustix-linux-procfs) (`COPYRIGHT`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### rustls 0.23.46

- License: Apache-2.0 OR ISC OR MIT
- Ships in: Docker image, macOS app, Windows app, Linux app
- Copyright:
  - Copyright (c) 2016, Joseph Birr-Pixton \<jpixton@gmail.com\>
  - Copyright (c) 2016 Joseph Birr-Pixton \<jpixton@gmail.com\>
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 50](#text-50-isc-license) (`LICENSE-ISC`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### rustls-native-certs 0.8.5

- License: Apache-2.0 OR ISC OR MIT
- Ships in: Docker image, Linux app
- Copyright:
  - Copyright (c) 2016, Joseph Birr-Pixton \<jpixton@gmail.com\>
  - Copyright (c) 2016 Joseph Birr-Pixton \<jpixton@gmail.com\>
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 50](#text-50-isc-license) (`LICENSE-ISC`), [Text 57](#text-57-license-of-rustls-native-certs) (`LICENSE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### rustls-pki-types 1.16.0

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Copyright:
  - Copyright 2023 Dirkjan Ochtman
  - Copyright (c) 2023 Dirkjan Ochtman \<dirkjan@ochtman.nl\>
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### rustls-platform-verifier 0.7.1

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Copyright:
  - Copyright (c) 2022 1Password
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 66](#text-66-mit-license) (`LICENSE-MIT`)

### rustls-webpki 0.103.17

- License: ISC
- Ships in: Docker image, macOS app, Windows app, Linux app
- Copyright:
  - Copyright 2015 Brian Smith.
- Texts: [Text 52](#text-52-isc-license) (`LICENSE`)

### rustybuzz 0.20.1

- License: MIT
- Ships in: macOS app, Windows app, Linux app
- Authors: Caleb Maclennan \<caleb@alerque.com\>, Laurenz Stampfl \<laurenz.stampfl@gmail.com\>, Yevhenii Reizner \<razrfalcon@gmail.com\>, خالد حسني (Khaled Hosny) \<khaled@aliftype.com\>
- Copyright:
  - Copyright (c) HarfBuzz developers
  - Copyright (c) 2020 Yevhenii Reizner
  - Copyright (c) Microsoft Corporation.
- Texts: [Text 64](#text-64-mit-license) (`LICENSE`), [Text 79](#text-79-mit-license) (`scripts/ms-use/COPYING`)

### ryu 1.0.23

- License: Apache-2.0 OR BSL-1.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: David Tolnay \<dtolnay@gmail.com\>
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 23](#text-23-boost-software-license-10) (`LICENSE-BOOST`)

### same-file 1.0.6

- License: Unlicense/MIT
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Authors: Andrew Gallant \<jamslam@gmail.com\>
- Copyright:
  - Copyright (c) 2017 Andrew Gallant
- Texts: [Text 25](#text-25-copying-of-aho-corasick) (`COPYING`), [Text 64](#text-64-mit-license) (`LICENSE-MIT`), [Text 108](#text-108-the-unlicense) (`UNLICENSE`)

### schemars 1.2.3

- License: MIT
- Ships in: Docker image
- Authors: Graham Esau \<gesau@hotmail.co.uk\>
- Copyright:
  - Copyright (c) 2019 Graham Esau
- Texts: [Text 66](#text-66-mit-license) (`LICENSE`)

### scopeguard 1.2.0

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Authors: bluss
- Copyright:
  - Copyright (c) 2016-2019 Ulrik Sverdrup "bluss" and scopeguard developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### security-framework 3.7.0

- License: MIT OR Apache-2.0
- Ships in: macOS app
- Authors: Steven Fackler \<sfackler@gmail.com\>, Kornel \<kornel@geekhood.net\>
- Copyright:
  - Copyright (c) 2015 Steven Fackler
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 64](#text-64-mit-license) (`LICENSE-MIT`)

### security-framework-sys 2.17.0

- License: MIT OR Apache-2.0
- Ships in: macOS app
- Authors: Steven Fackler \<sfackler@gmail.com\>, Kornel \<kornel@geekhood.net\>
- Copyright:
  - Copyright (c) 2015 Steven Fackler
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 64](#text-64-mit-license) (`LICENSE-MIT`)

### semver 1.0.28

- License: MIT OR Apache-2.0
- Ships in: macOS app, Windows app, Linux app
- Authors: David Tolnay \<dtolnay@gmail.com\>
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### serde 1.0.229

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Authors: Erick Tryzelaar \<erick.tryzelaar@gmail.com\>, David Tolnay \<dtolnay@gmail.com\>
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### serde_core 1.0.229

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Authors: Erick Tryzelaar \<erick.tryzelaar@gmail.com\>, David Tolnay \<dtolnay@gmail.com\>
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### serde_json 1.0.154

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### serde_path_to_error 0.1.20

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: David Tolnay \<dtolnay@gmail.com\>
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### serde_urlencoded 0.7.1

- License: MIT/Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Anthony Ramine \<n.oxyde@gmail.com\>
- Copyright:
  - Copyright (c) 2016 Anthony Ramine
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### sha1 0.10.7

- License: MIT OR Apache-2.0
- Ships in: macOS app, Windows app, Linux app
- Authors: RustCrypto Developers
- Copyright:
  - Copyright (c) 2006-2009 Graydon Hoare
  - Copyright (c) 2009-2013 Mozilla Foundation
  - Copyright (c) 2016 Artyom Pavlov
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### sha2 0.10.9

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Authors: RustCrypto Developers
- Copyright:
  - Copyright (c) 2006-2009 Graydon Hoare
  - Copyright (c) 2009-2013 Mozilla Foundation
  - Copyright (c) 2016 Artyom Pavlov
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### sha2 0.11.1

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: RustCrypto Developers
- Copyright:
  - Copyright (c) 2016-2026 The RustCrypto Project Developers
  - Copyright (c) 2016 Artyom Pavlov
  - Copyright (c) 2009-2013 Mozilla Foundation
  - Copyright (c) 2006-2009 Graydon Hoare
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### sharded-slab 0.1.7

- License: MIT
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Eliza Weisman \<eliza@buoyant.io\>
- Copyright:
  - Copyright (c) 2019 Eliza Weisman
- Texts: [Text 63](#text-63-mit-license) (`LICENSE`)

### signal-hook-registry 1.4.8

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Linux app
- Authors: Michal 'vorner' Vaner \<vorner@vorner.cz\>, Masaki Hara \<ackie.h.gmai@gmail.com\>
- Copyright:
  - Copyright (c) 2017 tokio-jsonrpc developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### signature 2.2.0

- License: Apache-2.0 OR MIT
- Ships in: macOS app, Windows app, Linux app
- Authors: RustCrypto Developers
- Copyright:
  - Copyright (c) 2018-2023 RustCrypto Developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### simd-adler32 0.3.10

- License: MIT
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Authors: Marvin Countryman \<me@maar.vin\>
- Copyright:
  - Copyright (c) \[2021\] \[Marvin Countryman\]
- Texts: [Text 66](#text-66-mit-license) (`LICENSE.md`)

### simdutf8 0.1.5

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Hans Kratz \<hans@appfour.com\>
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-Apache`), [Text 66](#text-66-mit-license) (`LICENSE-MIT`)

### simplecss 0.2.2

- License: Apache-2.0 OR MIT
- Ships in: macOS app, Windows app, Linux app
- Copyright:
  - Copyright (c) 2018 Reizner Evgeniy
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 64](#text-64-mit-license) (`LICENSE-MIT`)

### siphasher 1.0.4

- License: MIT OR Apache-2.0
- Ships in: macOS app, Windows app, Linux app, web UI
- Authors: Frank Denis \<github@pureftpd.org\>
- Copyright:
  - Copyright 2012-2016 The Rust Project Developers.
  - Copyright 2016-2026 Frank Denis.
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 28](#text-28-copying-of-siphasher) (`COPYING`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### slab 0.4.12

- License: MIT
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Authors: Carl Lerche \<me@carllerche.com\>
- Copyright:
  - Copyright (c) 2019 Carl Lerche
- Texts: [Text 63](#text-63-mit-license) (`LICENSE`)

### slotmap 1.1.1

- License: Zlib
- Ships in: macOS app, Windows app, Linux app
- Authors: Orson Peters \<orsonpeters@gmail.com\>
- Copyright:
  - Copyright (c) 2021 Orson Peters \<orsonpeters@gmail.com\>
- Texts: [Text 112](#text-112-zlib-license) (`LICENSE`)

### smallvec 1.16.5

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Authors: The Servo Project Developers
- Copyright:
  - Copyright (c) 2018 The Servo Project Developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### snap 1.1.2

- License: BSD-3-Clause
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Andrew Gallant \<jamslam@gmail.com\>
- Copyright:
  - Copyright 2011, The Snappy-Rust Authors. All rights reserved.
- Texts: [Text 17](#text-17-bsd-3-clause-license) (`COPYING`)

### socket2 0.6.5

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Alex Crichton \<alex@alexcrichton.com\>, Thomas de Zeeuw \<thomasdezeeuw@gmail.com\>
- Copyright:
  - Copyright (c) 2014 Alex Crichton
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### spin 0.9.9

- License: MIT
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Mathijs van de Nes \<git@mathijs.vd-nes.nl\>, John Ericson \<git@JohnEricson.me\>, Joshua Barretto \<joshua.s.barretto@gmail.com\>
- Copyright:
  - Copyright (c) 2014 Mathijs van de Nes
- Texts: [Text 64](#text-64-mit-license) (`LICENSE`)

### spirv 0.4.0+sdk-1.4.341.0

- License: Apache-2.0
- Ships in: Windows app, Linux app
- Authors: Lei Zhang \<antiagainst@gmail.com\>
- Copyright:
  - Copyright (c) Lei Zhang \<antiagainst@gmail.com\>
- Texts: [Text 1](#text-1-apache-license-20) (`standard Apache-2.0 text`)

### sqlx 0.8.6

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Ryan Leckey \<leckey.ryan@gmail.com\>, Austin Bonander \<austin.bonander@gmail.com\>, Chloe Ross \<orangesnowfox@gmail.com\>, Daniel Akhterov \<akhterovd@gmail.com\>
- Copyright:
  - Copyright 2020 LaunchBadge, LLC
  - Copyright (c) 2020 LaunchBadge, LLC
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### sqlx-core 0.8.6

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Ryan Leckey \<leckey.ryan@gmail.com\>, Austin Bonander \<austin.bonander@gmail.com\>, Chloe Ross \<orangesnowfox@gmail.com\>, Daniel Akhterov \<akhterovd@gmail.com\>
- Copyright:
  - Copyright 2020 LaunchBadge, LLC
  - Copyright (c) 2020 LaunchBadge, LLC
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### sqlx-sqlite 0.8.6

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Ryan Leckey \<leckey.ryan@gmail.com\>, Austin Bonander \<austin.bonander@gmail.com\>, Chloe Ross \<orangesnowfox@gmail.com\>, Daniel Akhterov \<akhterovd@gmail.com\>
- Copyright:
  - Copyright 2020 LaunchBadge, LLC
  - Copyright (c) 2020 LaunchBadge, LLC
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### sse-stream 0.2.6

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: 4t145 \<u4t145@163.com\>
- Copyright:
  - Copyright (c) 2024 4t145
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 66](#text-66-mit-license) (`LICENSE-MIT`)

### stable_deref_trait 1.2.1

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Authors: Robert Grosse \<n210241048576@gmail.com\>
- Copyright:
  - Copyright (c) 2017 Robert Grosse
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### static_assertions 1.1.0

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Nikolai Vazquez
- Copyright:
  - Copyright (c) 2017 Nikolai Vazquez
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 66](#text-66-mit-license) (`LICENSE-MIT`)

### str_indices 0.4.4

- License: MIT OR Apache-2.0
- Ships in: macOS app, Windows app, Linux app, web UI
- Authors: Nathan Vegdahl \<cessen@cessen.com\>
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 66](#text-66-mit-license) (`LICENSE-MIT`)

### strict-num 0.1.1

- License: MIT
- Ships in: macOS app, Windows app, Linux app
- Authors: Yevhenii Reizner \<razrfalcon@gmail.com\>
- Copyright:
  - Copyright (c) 2022 Yevhenii Reizner
- Texts: [Text 63](#text-63-mit-license) (`LICENSE`)

### string_cache 0.8.9

- License: MIT OR Apache-2.0
- Ships in: macOS app, Windows app, Linux app, web UI
- Authors: The Servo Project Developers
- Copyright:
  - Copyright (c) 2012-2013 Mozilla Foundation
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### subtle 2.6.1

- License: BSD-3-Clause
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Isis Lovecruft \<isis@patternsinthevoid.net\>, Henry de Valence \<hdevalence@hdevalence.ca\>
- Copyright:
  - Copyright (c) 2016-2017 Isis Agora Lovecruft, Henry de Valence. All rights reserved.
  - Copyright (c) 2016-2024 Isis Agora Lovecruft. All rights reserved.
- Texts: [Text 15](#text-15-bsd-3-clause-license) (`LICENSE`)

### svgtypes 0.16.2

- License: Apache-2.0 OR MIT
- Ships in: macOS app, Windows app, Linux app
- Copyright:
  - Copyright (c) 2018 Yevhenii Reizner
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### sync_wrapper 1.0.2

- License: Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Actyx AG \<developer@actyx.io\>
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE`)

### syntect 5.3.0

- License: MIT
- Ships in: macOS app, Windows app, Linux app, web UI
- Authors: Tristan Hume \<tristan@thume.ca\>
- Copyright:
  - Copyright (c) 2017 Tristan Hume, Keith Hall, Google Inc and other contributors
- Texts: [Text 66](#text-66-mit-license) (`LICENSE.txt`)

### system-configuration 0.7.0

- License: MIT OR Apache-2.0
- Ships in: macOS app
- Authors: Mullvad VPN
- Copyright:
  - Copyright (c) 2024 Mullvad VPN AB
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### system-configuration-sys 0.6.0

- License: MIT OR Apache-2.0
- Ships in: macOS app
- Authors: Mullvad VPN
- Copyright:
  - Copyright (c) 2024 Mullvad VPN AB
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### taffy 0.15.1

- License: MIT
- Ships in: macOS app, Windows app, Linux app, web UI
- Authors: Alice Cecile \<alice.i.cecile@gmail.com\>, Johnathan Kelley \<jkelleyrtp@gmail.com\>, Nico Burns \<nico@nicoburns.com\>
- Copyright:
  - Copyright (c) 2018 Visly Inc.
  - Copyright (c) 2026 Taffy Authors
- Texts: [Text 66](#text-66-mit-license) (`LICENSE`)

### tar 0.4.46

- License: MIT OR Apache-2.0
- Ships in: macOS app, Windows app, Linux app
- Authors: Alex Crichton \<alex@alexcrichton.com\>
- Copyright:
  - Copyright (c) The tar-rs Project Contributors
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### tendril 0.4.3

- License: MIT/Apache-2.0
- Ships in: macOS app, Windows app, Linux app, web UI
- Authors: Keegan McAllister \<mcallister.keegan@gmail.com\>, Simon Sapin \<simon.sapin@exyr.org\>, Chris Morgan \<me@chrismorgan.info\>
- Copyright:
  - Copyright (c) 2015 Keegan McAllister
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### thiserror 1.0.69

- License: MIT OR Apache-2.0
- Ships in: macOS app, Windows app, Linux app, web UI
- Authors: David Tolnay \<dtolnay@gmail.com\>
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### thiserror 2.0.21

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Authors: David Tolnay \<dtolnay@gmail.com\>
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### thread_local 1.1.10

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Amanieu d'Antras \<amanieu@gmail.com\>
- Copyright:
  - Copyright (c) 2016 The Rust Project Developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### thrift 0.17.0

- License: Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Apache Thrift Developers \<dev@thrift.apache.org\>
- Copyright:
  - Copyright (C) 2006 - 2019, The Apache Software Foundation
- Texts: [Text 1](#text-1-apache-license-20) (`standard Apache-2.0 text`), [Text 92](#text-92-notice-of-thrift) (`NOTICE`)

### tiny-skia 0.11.4

- License: BSD-3-Clause
- Ships in: macOS app, Windows app, Linux app
- Authors: Yevhenii Reizner \<razrfalcon@gmail.com\>
- Copyright:
  - Copyright (c) 2011 Google Inc. All rights reserved.
  - Copyright (c) 2020 Yevhenii Reizner All rights reserved.
- Texts: [Text 17](#text-17-bsd-3-clause-license) (`LICENSE`)

### tiny-skia-path 0.11.4

- License: BSD-3-Clause
- Ships in: macOS app, Windows app, Linux app
- Authors: Yevhenii Reizner \<razrfalcon@gmail.com\>
- Copyright:
  - Copyright (c) 2011 Google Inc. All rights reserved.
  - Copyright (c) 2020 Yevhenii Reizner All rights reserved.
- Texts: [Text 17](#text-17-bsd-3-clause-license) (`LICENSE`)

### tinystr 0.8.5

- License: Unicode-3.0
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Authors: The ICU4X Project Developers
- Copyright:
  - Copyright © 2020-2024 Unicode, Inc.
- Texts: [Text 109](#text-109-unicode-license-v3) (`LICENSE`)

### tinyvec 1.13.3

- License: Zlib OR Apache-2.0 OR MIT
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Authors: Lokathor \<zefria@gmail.com\>
- Copyright:
  - Copyright (c) 2019 Daniel "Lokathor" Gee.
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE.md`), [Text 63](#text-63-mit-license) (`LICENSE-MIT.md`), [Text 112](#text-112-zlib-license) (`LICENSE-ZLIB.md`)

### tokio 1.54.1

- License: MIT
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Authors: Tokio Contributors \<team@tokio.rs\>
- Copyright:
  - Copyright (c) Tokio Contributors
- Texts: [Text 66](#text-66-mit-license) (`LICENSE`)

### tokio-rustls 0.26.6

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Copyright:
  - Copyright 2017 quininer kel
  - Copyright (c) 2017 quininer kel
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### tokio-stream 0.1.19

- License: MIT
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Tokio Contributors \<team@tokio.rs\>
- Copyright:
  - Copyright (c) Tokio Contributors
- Texts: [Text 66](#text-66-mit-license) (`LICENSE`)

### tokio-tungstenite 0.28.0

- License: MIT
- Ships in: macOS app, Windows app, Linux app
- Authors: Daniel Abramov \<dabramov@snapview.de\>, Alexey Galakhov \<agalakhov@snapview.de\>
- Copyright:
  - Copyright (c) 2017 Daniel Abramov
  - Copyright (c) 2017 Alexey Galakhov
- Texts: [Text 63](#text-63-mit-license) (`LICENSE`)

### tokio-util 0.7.20

- License: MIT
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Tokio Contributors \<team@tokio.rs\>
- Copyright:
  - Copyright (c) Tokio Contributors
- Texts: [Text 66](#text-66-mit-license) (`LICENSE`)

### tower 0.5.3

- License: MIT
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Tower Maintainers \<team@tower-rs.com\>
- Copyright:
  - Copyright (c) 2019 Tower Contributors
- Texts: [Text 63](#text-63-mit-license) (`LICENSE`)

### tower-http 0.6.11

- License: MIT
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Tower Maintainers \<team@tower-rs.com\>
- Copyright:
  - Copyright (c) 2019-2021 Tower Contributors
- Texts: [Text 63](#text-63-mit-license) (`LICENSE`)

### tower-http 0.7.1

- License: MIT
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Tower Maintainers \<team@tower-rs.com\>
- Copyright:
  - Copyright (c) 2019-2021 Tower Contributors
- Texts: [Text 63](#text-63-mit-license) (`LICENSE`)

### tower-layer 0.3.3

- License: MIT
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Tower Maintainers \<team@tower-rs.com\>
- Copyright:
  - Copyright (c) 2019 Tower Contributors
- Texts: [Text 63](#text-63-mit-license) (`LICENSE`)

### tower-service 0.3.3

- License: MIT
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Tower Maintainers \<team@tower-rs.com\>
- Copyright:
  - Copyright (c) 2019 Tower Contributors
- Texts: [Text 63](#text-63-mit-license) (`LICENSE`)

### tracing 0.1.44

- License: MIT
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Eliza Weisman \<eliza@buoyant.io\>, Tokio Contributors \<team@tokio.rs\>
- Copyright:
  - Copyright (c) 2019 Tokio Contributors
- Texts: [Text 63](#text-63-mit-license) (`LICENSE`)

### tracing-core 0.1.36

- License: MIT
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Tokio Contributors \<team@tokio.rs\>
- Copyright:
  - Copyright (c) 2019 Tokio Contributors
  - Copyright (c) 2014 Mathijs van de Nes
- Texts: [Text 63](#text-63-mit-license) (`LICENSE`), [Text 64](#text-64-mit-license) (`src/spin/LICENSE`)

### tracing-log 0.2.0

- License: MIT
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Tokio Contributors \<team@tokio.rs\>
- Copyright:
  - Copyright (c) 2019 Tokio Contributors
- Texts: [Text 63](#text-63-mit-license) (`LICENSE`)

### tracing-subscriber 0.3.23

- License: MIT
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Eliza Weisman \<eliza@buoyant.io\>, David Barsky \<me@davidbarsky.com\>, Tokio Contributors \<team@tokio.rs\>
- Copyright:
  - Copyright (c) 2019 Tokio Contributors
- Texts: [Text 63](#text-63-mit-license) (`LICENSE`)

### triomphe 0.1.17

- License: MIT OR Apache-2.0
- Ships in: macOS app, Windows app, Linux app, web UI
- Authors: Manish Goregaokar \<manishsmail@gmail.com\>, The Servo Project Developers
- Copyright:
  - Copyright (c) 2019 Manish Goregaokar
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 66](#text-66-mit-license) (`LICENSE-MIT`)

### try-lock 0.2.5

- License: MIT
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Sean McArthur \<sean@seanmonstar.com\>
- Copyright:
  - Copyright (c) 2018-2023 Sean McArthur
  - Copyright (c) 2016 Alex Crichton
- Texts: [Text 63](#text-63-mit-license) (`LICENSE`)

### ttf-parser 0.25.1

- License: MIT OR Apache-2.0
- Ships in: macOS app, Windows app, Linux app, web UI
- Authors: Caleb Maclennan \<caleb@alerque.com\>, Laurenz Stampfl \<laurenz.stampfl@gmail.com\>, Yevhenii Reizner \<razrfalcon@gmail.com\>, خالد حسني (Khaled Hosny) \<khaled@aliftype.com\>
- Copyright:
  - Copyright (c) 2018 Yevhenii Reizner
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### tungstenite 0.28.0

- License: MIT OR Apache-2.0
- Ships in: macOS app, Windows app, Linux app
- Authors: Alexey Galakhov, Daniel Abramov
- Copyright:
  - Copyright (c) 2017 Alexey Galakhov
  - Copyright (c) 2016 Jason Housley
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### two-face 0.4.5

- License: MIT OR Apache-2.0
- Ships in: macOS app, Windows app, Linux app, web UI
- Copyright:
  - Copyright (c) 2023-2023 The \`two-face\` developers (https://github.com/CosmicHorrorDev/two-face).
  - Copyright (c) 2012-2014 John Nilsson
  - Copyright (c) 2020 Simon Rowe
  - Copyright (c) 2012, Colin T.A. Gray
  - Copyright 2014 Matt Neuburg \<http://www.apeth.net/matt/default.html\>
  - Copyright 2015 Jakub Jirutka \<jakub@jirutka.cz\> and the Asciidoctor Project.
  - Copyright (c) 2015
  - Copyright (c) 2012-2020 The Sublime CMake authors
  - Copyright (c) 2019 sustained
  - Copyright (c) 2018 Varun Nayyar
  - Copyright (c) 2019 Michael Lyons
  - Copyright (c) 2016 Adam Schubert
  - Copyright 2014-2015 Manas Technology Solutions.
  - Copyright (c) 2020
  - Copyright 2014 Asbjorn Enge
  - Copyright (c) 2016 Zayn Ali
  - Copyright (c) 2017 Po Chen
  - Copyright (c) 2013-2014 Alex Neslusan
  - Copyright (c) 2020 Mario Zaizar
  - Copyright (c) 2017 Phidica Veia
  - Copyright (c) 2013 carsonoid
  - Copyright (c) 2014, Andrew Fricke
  - Copyright (c) 2015 Andres Suarez
  - Copyright (c) 2016-2021 Viktor Qvarfordt and other contributors
  - Copyright 2012-2014 Vladimir Kostyukov
  - Copyright (c) 2013 Peter Zotov \<whitequark@whitequark.org\>
  - Copyright (c) 2012 Paul Miller (http://paulmillr.com/), Jeremy Ashkenas
  - Copyright (c) 2012 Anton S. Gnidenko (aka tosher)
  - Copyright 2014 Sublime HQ Pty Ltd
  - Copyright (c) 2014 Brandon Wamboldt
  - Copyright (c) 2015 K. Adam Christensen
  - Copyright (c) 2016 Wout Mertens
  - Copyright (c) 2014, Jez Cope
  - Copyright (c) Microsoft Corporation
  - Copyright (c) 2013-2014 Yuxi Evan You
  - Copyright (c) 2014 Peter Souter
  - Copyright (c) 2017 b123400
  - Copyright (c) 2013 Sergey Kozlov
  - Copyright (c) 2016 Andriy Hrytskiv Tatu Aalto
  - Copyright (c) 2018 Koen Lageveen
  - Copyright 2014-2015 SaltStack Team
  - Copyright (c) 2014 Slim Team
  - Copyright (c) 2011-2013 Billy Moon \<billy@itaccess.org\>
  - Copyright (c) 2013 Dmitriy Kubyshkin \<dmitriy@kubyshkin.ru\>
  - Copyright (c) 2015+ uniqpath
  - Copyright (c) 2018 Cornelius Ukena
  - Copyright (c) 2014 Matthew Alexander \<matt@queg.net\>
  - Copyright 2014 Clams
  - Copyright (c) 2021 Jason Williams
  - Copyright (c) 2016 Alex Louden
  - Copyright (c) 2014 Salvatore Gentile
  - Copyright (c) 2013-2016 Evan You
  - Copyright (c) 2018 Jeff Fowler
  - Copyright (c) 2022-2024 Víctor González Prieto
  - Copyright (c) 2014 hesstobi
  - Copyright (c) 2015 Brandon Wamboldt
  - Copyright (c) 2021 Keith Hall
  - Copyright (c) 2019
  - Copyright (c) 2021 Bartłomiej Maryńczak
- Note: Also in the web UI, which cargo tree does not show: nsh-base loads two-face's syntax definitions in the browser from nsh-syntaxes.bin, a copy of two-face's dump that \`nsh package --target web\` puts beside the WebAssembly module.
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 1](#text-1-apache-license-20) (`generated/acknowledgements_full.bin: syntaxes/02_Extra/Jsonnet/LICENSE`), [Text 1](#text-1-apache-license-20) (`generated/acknowledgements_full.bin: syntaxes/02_Extra/Kotlin/LICENSE`), [Text 1](#text-1-apache-license-20) (`generated/acknowledgements_full.bin: syntaxes/02_Extra/Lean/LICENSE`), [Text 1](#text-1-apache-license-20) (`generated/acknowledgements_full.bin: syntaxes/02_Extra/NSIS/LICENSE`), [Text 1](#text-1-apache-license-20) (`generated/acknowledgements_full.bin: syntaxes/02_Extra/SystemVerilog/LICENSE`), [Text 1](#text-1-apache-license-20) (`generated/acknowledgements_full.bin: syntaxes/02_Extra/TypeScript/LICENSE`), [Text 8](#text-8-bsd-2-clause-license) (`generated/acknowledgements_full.bin: syntaxes/02_Extra/Apache/LICENSE`), [Text 9](#text-9-bsd-2-clause-license) (`generated/acknowledgements_full.bin: syntaxes/02_Extra/HTML (Twig)/LICENSE`), [Text 10](#text-10-bsd-2-clause-license) (`generated/acknowledgements_full.bin: syntaxes/02_Extra/Org mode/LICENSE`), [Text 58](#text-58-license-of-two-face) (`generated/acknowledgements_full.bin: syntaxes/02_Extra/Crystal/LICENSE`), [Text 59](#text-59-license-of-two-face) (`generated/acknowledgements_full.bin: syntaxes/02_Extra/SLS/LICENSE`), [Text 63](#text-63-mit-license) (`generated/acknowledgements_full.bin: syntaxes/01_Packages/Rust/LICENSE.txt`), [Text 63](#text-63-mit-license) (`generated/acknowledgements_full.bin: syntaxes/02_Extra/Dart/LICENSE`), [Text 63](#text-63-mit-license) (`generated/acknowledgements_full.bin: syntaxes/02_Extra/PureScript/NOTICE`), [Text 64](#text-64-mit-license) (`generated/acknowledgements_full.bin: syntaxes/02_Extra/AWK/LICENSE`), [Text 64](#text-64-mit-license) (`generated/acknowledgements_full.bin: syntaxes/02_Extra/CFML/LICENSE.md`), [Text 64](#text-64-mit-license) (`generated/acknowledgements_full.bin: syntaxes/02_Extra/Crontab/cron_descriptor/LICENSE`), [Text 64](#text-64-mit-license) (`generated/acknowledgements_full.bin: syntaxes/02_Extra/Docker/LICENSE`), [Text 64](#text-64-mit-license) (`generated/acknowledgements_full.bin: syntaxes/02_Extra/DotENV/LICENSE`), [Text 64](#text-64-mit-license) (`generated/acknowledgements_full.bin: syntaxes/02_Extra/Elm/LICENSE`), [Text 64](#text-64-mit-license) (`generated/acknowledgements_full.bin: syntaxes/02_Extra/Email/LICENSE.md`), [Text 64](#text-64-mit-license) (`generated/acknowledgements_full.bin: syntaxes/02_Extra/Groff/LICENSE`), [Text 64](#text-64-mit-license) (`generated/acknowledgements_full.bin: syntaxes/02_Extra/LiveScript/LICENSE`), [Text 64](#text-64-mit-license) (`generated/acknowledgements_full.bin: syntaxes/02_Extra/Ninja/LICENSE`), [Text 64](#text-64-mit-license) (`generated/acknowledgements_full.bin: syntaxes/02_Extra/Nix/LICENSE`), [Text 64](#text-64-mit-license) (`generated/acknowledgements_full.bin: syntaxes/02_Extra/Protobuf/LICENSE`), [Text 64](#text-64-mit-license) (`generated/acknowledgements_full.bin: syntaxes/02_Extra/Puppet/LICENSE`), [Text 64](#text-64-mit-license) (`generated/acknowledgements_full.bin: syntaxes/02_Extra/QML/LICENSE`), [Text 64](#text-64-mit-license) (`generated/acknowledgements_full.bin: syntaxes/02_Extra/Robot/LICENSE`), [Text 64](#text-64-mit-license) (`generated/acknowledgements_full.bin: syntaxes/02_Extra/Swift/LICENSE`), [Text 64](#text-64-mit-license) (`generated/acknowledgements_full.bin: syntaxes/02_Extra/VimL/LICENSE`), [Text 64](#text-64-mit-license) (`generated/acknowledgements_full.bin: syntaxes/02_Extra/Vue/LICENSE`), [Text 64](#text-64-mit-license) (`generated/acknowledgements_full.bin: syntaxes/02_Extra/gnuplot/LICENSE`), [Text 66](#text-66-mit-license) (`LICENSE-MIT`), [Text 66](#text-66-mit-license) (`generated/acknowledgements_full.bin: syntaxes/02_Extra/Ada/LICENSE`), [Text 66](#text-66-mit-license) (`generated/acknowledgements_full.bin: syntaxes/02_Extra/CMake/LICENSE`), [Text 66](#text-66-mit-license) (`generated/acknowledgements_full.bin: syntaxes/02_Extra/CoffeeScript/LICENSE`), [Text 66](#text-66-mit-license) (`generated/acknowledgements_full.bin: syntaxes/02_Extra/Crontab/LICENSE`), [Text 66](#text-66-mit-license) (`generated/acknowledgements_full.bin: syntaxes/02_Extra/Elixir/LICENSE`), [Text 66](#text-66-mit-license) (`generated/acknowledgements_full.bin: syntaxes/02_Extra/Fish/LICENSE`), [Text 66](#text-66-mit-license) (`generated/acknowledgements_full.bin: syntaxes/02_Extra/JavaScript (Babel)/LICENSE`), [Text 66](#text-66-mit-license) (`generated/acknowledgements_full.bin: syntaxes/02_Extra/LLVM/LICENSE.txt`), [Text 66](#text-66-mit-license) (`generated/acknowledgements_full.bin: syntaxes/02_Extra/SCSS_Sass/LICENSE`), [Text 66](#text-66-mit-license) (`generated/acknowledgements_full.bin: syntaxes/02_Extra/SublimeEthereum/LICENSE`), [Text 66](#text-66-mit-license) (`generated/acknowledgements_full.bin: syntaxes/02_Extra/Svelte/LICENSE`), [Text 66](#text-66-mit-license) (`generated/acknowledgements_full.bin: syntaxes/02_Extra/TOML/LICENSE`), [Text 66](#text-66-mit-license) (`generated/acknowledgements_full.bin: syntaxes/02_Extra/Terraform/LICENSE`), [Text 66](#text-66-mit-license) (`generated/acknowledgements_full.bin: syntaxes/02_Extra/cmd-help/LICENSE.txt`), [Text 66](#text-66-mit-license) (`generated/acknowledgements_full.bin: syntaxes/02_Extra/http-request-response/LICENSE`), [Text 66](#text-66-mit-license) (`generated/acknowledgements_full.bin: syntaxes/02_Extra/varlink/LICENSE`), [Text 66](#text-66-mit-license) (`generated/acknowledgements_full.bin: syntaxes/02_Extra/vscode-wgsl/LICENSE`), [Text 70](#text-70-mit-license) (`generated/acknowledgements_full.bin: syntaxes/02_Extra/AsciiDoc/LICENSE`), [Text 70](#text-70-mit-license) (`generated/acknowledgements_full.bin: syntaxes/02_Extra/Slim/LICENSE`), [Text 80](#text-80-mit-license) (`generated/acknowledgements_full.bin: syntaxes/02_Extra/Julia/LICENSE`), [Text 81](#text-81-mit-license) (`generated/acknowledgements_full.bin: syntaxes/02_Extra/MediaWiki/license.md`), [Text 82](#text-82-mit-license) (`generated/acknowledgements_full.bin: syntaxes/02_Extra/Nginx/LICENSE.md`), [Text 83](#text-83-mit-license) (`generated/acknowledgements_full.bin: syntaxes/02_Extra/PowerShell/LICENSE`), [Text 84](#text-84-mit-license) (`generated/acknowledgements_full.bin: syntaxes/02_Extra/Stylus/LICENSE`), [Text 85](#text-85-mit-license) (`generated/acknowledgements_full.bin: syntaxes/02_Extra/Zig/LICENSE`), [Text 86](#text-86-mit-license) (`generated/acknowledgements_full.bin: syntaxes/02_Extra/hosts/LICENSE.md`)

### twox-hash 1.6.3

- License: MIT
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Jake Goulding \<jake.goulding@gmail.com\>
- Copyright:
  - Copyright (c) 2015 Jake Goulding
- Texts: [Text 64](#text-64-mit-license) (`LICENSE.txt`)

### twox-hash 2.1.5

- License: MIT
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Jake Goulding \<jake.goulding@gmail.com\>
- Copyright:
  - Copyright (c) 2015 Jake Goulding
- Texts: [Text 64](#text-64-mit-license) (`LICENSE.txt`)

### typed-path 0.13.0

- License: MIT OR Apache-2.0
- Ships in: macOS app, Windows app, Linux app
- Authors: Chip Senkbeil \<chip@senkbeil.org\>
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### typenum 1.20.1

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Copyright:
  - Copyright 2014 Paho Lurie-Gregg
  - Copyright (c) 2014 Paho Lurie-Gregg
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 60](#text-60-license-of-typenum) (`LICENSE`), [Text 64](#text-64-mit-license) (`LICENSE-MIT`)

### unicase 2.10.0

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Sean McArthur \<sean@seanmonstar.com\>
- Copyright:
  - Copyright (c) 2014-2026 Sean McArthur
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### unicode-bidi 0.3.18

- License: MIT OR Apache-2.0
- Ships in: macOS app, Windows app, Linux app, web UI
- Authors: The Servo Project Developers
- Copyright:
  - Copyright (c) 2015 The Rust Project Developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 44](#text-44-copyright-of-unicode-bidi) (`COPYRIGHT`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### unicode-bidi-mirroring 0.4.0

- License: MIT/Apache-2.0
- Ships in: macOS app, Windows app, Linux app
- Authors: Yevhenii Reizner \<razrfalcon@gmail.com\>
- Copyright:
  - Copyright (c) 2020 Yevhenii Reizner
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 64](#text-64-mit-license) (`LICENSE-MIT`)

### unicode-ccc 0.4.0

- License: MIT/Apache-2.0
- Ships in: macOS app, Windows app, Linux app
- Authors: Yevhenii Reizner \<razrfalcon@gmail.com\>
- Copyright:
  - Copyright (c) 2020 Yevhenii Reizner
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 64](#text-64-mit-license) (`LICENSE-MIT`)

### unicode-general-category 1.1.0

- License: Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: YesLogic Pty. Ltd. \<info@yeslogic.com\>
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE`)

### unicode-id 0.3.7

- License: MIT OR Apache-2.0
- Ships in: macOS app, Windows app, Linux app, web UI
- Authors: Boshen \<boshenc@gmail.com\>, erick.tryzelaar \<erick.tryzelaar@gmail.com\>, kwantam \<kwantam@gmail.com\>, Manish Goregaokar \<manishsmail@gmail.com\>
- Copyright:
  - Copyright (c) 2015 The Rust Project Developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 45](#text-45-copyright-of-unicode-id) (`COPYRIGHT`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### unicode-ident 1.0.27

- License: (MIT OR Apache-2.0) AND Unicode-3.0
- Ships in: macOS app, Windows app, Linux app, web UI
- Authors: David Tolnay \<dtolnay@gmail.com\>
- Copyright:
  - Copyright © 1991-2023 Unicode, Inc.
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`), [Text 111](#text-111-unicode-license-v3) (`LICENSE-UNICODE`)

### unicode-linebreak 0.1.5

- License: Apache-2.0
- Ships in: macOS app, Windows app, Linux app, web UI
- Authors: Axel Forsman \<axelsfor@gmail.com\>
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE`)

### unicode-normalization 0.1.26

- License: (MIT OR Apache-2.0) AND Unicode-3.0
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Authors: kwantam \<kwantam@gmail.com\>, Manish Goregaokar \<manishsmail@gmail.com\>
- Copyright:
  - Copyright (c) 2015 The Rust Project Developers
  - Copyright © 1991-2023 Unicode, Inc.
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 45](#text-45-copyright-of-unicode-id) (`COPYRIGHT`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`), [Text 111](#text-111-unicode-license-v3) (`LICENSE-UNICODE`)

### unicode-properties 0.1.5

- License: (MIT OR Apache-2.0) AND Unicode-3.0
- Ships in: macOS app, Windows app, Linux app, web UI
- Authors: Charles Lew \<crlf0710@gmail.com\>, Manish Goregaokar \<manishsmail@gmail.com\>
- Copyright:
  - Copyright (c) 2015 The Rust Project Developers
  - Copyright © 1991-2026 Unicode, Inc.
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 45](#text-45-copyright-of-unicode-id) (`COPYRIGHT`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`), [Text 111](#text-111-unicode-license-v3) (`LICENSE-UNICODE`)

### unicode-script 0.5.9

- License: MIT OR Apache-2.0
- Ships in: macOS app, Windows app, Linux app
- Authors: Manish Goregaokar \<manishsmail@gmail.com\>
- Copyright:
  - Copyright 2021 The Unicode-rs Developers
  - Copyright (c) 2019 Manish Goregaokar
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 66](#text-66-mit-license) (`LICENSE-MIT`)

### unicode-segmentation 1.13.3

- License: MIT OR Apache-2.0
- Ships in: macOS app, Windows app, Linux app, web UI
- Authors: kwantam \<kwantam@gmail.com\>, Manish Goregaokar \<manishsmail@gmail.com\>
- Copyright:
  - Copyright (c) 2015 The Rust Project Developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 45](#text-45-copyright-of-unicode-id) (`COPYRIGHT`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### unicode-vo 0.1.0

- License: MIT/Apache-2.0
- Ships in: macOS app, Windows app, Linux app
- Authors: Evgeniy Reizner \<razrfalcon@gmail.com\>
- Copyright:
  - Copyright (c) 2018 Reizner Evgeniy
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 64](#text-64-mit-license) (`LICENSE-MIT`)

### unicode-width 0.2.3

- License: MIT OR Apache-2.0
- Ships in: macOS app, Windows app, Linux app, web UI
- Authors: kwantam \<kwantam@gmail.com\>, Manish Goregaokar \<manishsmail@gmail.com\>
- Copyright:
  - Copyright (c) 2015 The Rust Project Developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 45](#text-45-copyright-of-unicode-id) (`COPYRIGHT`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### untrusted 0.9.0

- License: ISC
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Brian Smith \<brian@briansmith.org\>
- Copyright:
  - Copyright 2015-2016 Brian Smith.
- Texts: [Text 53](#text-53-isc-license) (`LICENSE.txt`)

### ureq 3.5.2

- License: MIT OR Apache-2.0
- Ships in: Windows app, Linux app
- Authors: Martin Algesten \<martin@algesten.se\>, Jacob Hoffman-Andrews \<ureq@hoffman-andrews.com\>
- Copyright:
  - Copyright (c) 2019 Martin Algesten
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 66](#text-66-mit-license) (`LICENSE-MIT`)

### ureq-proto 0.7.1

- License: MIT OR Apache-2.0
- Ships in: Windows app, Linux app
- Authors: Martin Algesten \<martin@algesten.se\>
- Copyright:
  - Copyright 2022 Martin Algesten
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE.txt`), [Text 63](#text-63-mit-license) (`LICENSE-MIT.txt`)

### url 2.5.8

- License: MIT OR Apache-2.0
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Authors: The rust-url developers
- Copyright:
  - Copyright (c) 2013-2025 The rust-url developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### usvg 0.46.0

- License: Apache-2.0 OR MIT
- Ships in: macOS app, Windows app, Linux app
- Copyright:
  - Copyright 2017 the Resvg Authors
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### utf-8 0.7.6

- License: MIT OR Apache-2.0
- Ships in: macOS app, Windows app, Linux app, web UI
- Authors: Simon Sapin \<simon.sapin@exyr.org\>
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### utf8-zero 0.8.1

- License: MIT OR Apache-2.0
- Ships in: Windows app, Linux app
- Authors: Simon Sapin \<simon.sapin@exyr.org\>, Martin Algesten \<martin@algesten.se\>
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### utf8_iter 1.1.0

- License: Apache-2.0 OR MIT
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Authors: Henri Sivonen \<hsivonen@hsivonen.fi\>
- Copyright:
  - Copyright Mozilla Foundation
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 46](#text-46-copyright-of-utf8_iter) (`COPYRIGHT`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### utf8parse 0.2.2

- License: Apache-2.0 OR MIT
- Ships in: macOS app, Windows app, Linux app
- Authors: Joe Wilm \<joe@jwilm.com\>, Christian Duerr \<contact@christianduerr.com\>
- Copyright:
  - Copyright (c) 2016 Joe Wilm
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### utf_types 1.0.0

- License: Apache-2.0 OR MIT
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Authors: Henri Sivonen \<hsivonen@hsivonen.fi\>
- Copyright:
  - Copyright Mozilla Foundation
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 47](#text-47-copyright-of-utf_types) (`COPYRIGHT`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### uuid 1.29.3

- License: Apache-2.0 OR MIT
- Ships in: Docker image, macOS app, Windows app, Linux app
- Copyright:
  - Copyright (c) 2014 The Rust Project Developers
  - Copyright (c) 2018 Ashley Mannix, Christopher Armstrong, Dylan DPC, Hunar Roop Kahlon
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### vte 0.15.0

- License: Apache-2.0 OR MIT
- Ships in: macOS app, Windows app, Linux app, web UI
- Authors: Joe Wilm \<joe@jwilm.com\>, Christian Duerr \<contact@christianduerr.com\>
- Copyright:
  - Copyright (c) 2016 Joe Wilm
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### walkdir 2.5.0

- License: Unlicense/MIT
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Authors: Andrew Gallant \<jamslam@gmail.com\>
- Copyright:
  - Copyright (c) 2015 Andrew Gallant
- Texts: [Text 25](#text-25-copying-of-aho-corasick) (`COPYING`), [Text 64](#text-64-mit-license) (`LICENSE-MIT`), [Text 108](#text-108-the-unlicense) (`UNLICENSE`)

### want 0.3.2

- License: MIT
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Sean McArthur \<sean@seanmonstar.com\>
- Copyright:
  - Copyright (c) 2018-2019 Sean McArthur
- Texts: [Text 63](#text-63-mit-license) (`LICENSE`)

### wayland-sys 0.31.11

- License: MIT
- Ships in: Linux app
- Authors: Elinor Berger \<elinor@safaradeg.net\>
- Copyright:
  - Copyright (c) 2015 Elinor Berger
- Texts: [Text 63](#text-63-mit-license) (`LICENSE.txt`)

### webpki-roots 0.26.11

- License: CDLA-Permissive-2.0
- Ships in: macOS app, Windows app, Linux app
- Texts: [Text 48](#text-48-community-data-license-agreement-permissive-20) (`LICENSE`)

### webpki-roots 1.0.12

- License: CDLA-Permissive-2.0
- Ships in: macOS app, Windows app, Linux app
- Texts: [Text 48](#text-48-community-data-license-agreement-permissive-20) (`LICENSE`)

### weezl 0.1.12

- License: MIT OR Apache-2.0
- Ships in: macOS app, Windows app, Linux app
- Authors: The image-rs Developers
- Copyright:
  - Copyright (c) HeroicKatora 2020
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 64](#text-64-mit-license) (`LICENSE-MIT`)

### wgpu 29.0.4

- License: MIT OR Apache-2.0
- Ships in: macOS app, Windows app, Linux app
- Authors: gfx-rs developers
- Copyright:
  - Copyright (c) 2025 The gfx-rs developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE.APACHE`), [Text 66](#text-66-mit-license) (`LICENSE.MIT`)

### wgpu-core 29.0.4

- License: MIT OR Apache-2.0
- Ships in: macOS app, Windows app, Linux app
- Authors: gfx-rs developers
- Copyright:
  - Copyright (c) 2025 The gfx-rs developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE.APACHE`), [Text 66](#text-66-mit-license) (`LICENSE.MIT`)

### wgpu-core-deps-apple 29.0.4

- License: MIT OR Apache-2.0
- Ships in: macOS app
- Authors: gfx-rs developers
- Copyright:
  - Copyright (c) 2025 The gfx-rs developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE.APACHE`), [Text 66](#text-66-mit-license) (`LICENSE.MIT`)

### wgpu-core-deps-windows-linux-android 29.0.4

- License: MIT OR Apache-2.0
- Ships in: Windows app, Linux app
- Authors: gfx-rs developers
- Copyright:
  - Copyright (c) 2025 The gfx-rs developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE.APACHE`), [Text 66](#text-66-mit-license) (`LICENSE.MIT`)

### wgpu-hal 29.0.4

- License: MIT OR Apache-2.0
- Ships in: macOS app, Windows app, Linux app
- Authors: gfx-rs developers
- Copyright:
  - Copyright (c) 2025 The gfx-rs developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE.APACHE`), [Text 66](#text-66-mit-license) (`LICENSE.MIT`)

### wgpu-naga-bridge 29.0.4

- License: MIT OR Apache-2.0
- Ships in: macOS app, Windows app, Linux app
- Authors: gfx-rs developers
- Copyright:
  - Copyright (c) 2025 The gfx-rs developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE.APACHE`), [Text 66](#text-66-mit-license) (`LICENSE.MIT`)

### wgpu-types 29.0.4

- License: MIT OR Apache-2.0
- Ships in: macOS app, Windows app, Linux app
- Authors: gfx-rs developers
- Copyright:
  - Copyright (c) 2025 The gfx-rs developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE.APACHE`), [Text 66](#text-66-mit-license) (`LICENSE.MIT`)

### which 8.0.6

- License: MIT
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Harry Fei \<tiziyuanfang@gmail.com\>, Jacob Kiesel \<jake@bitcrafters.co\>
- Copyright:
  - Copyright (c) 2015 fangyuanziti
- Texts: [Text 63](#text-63-mit-license) (`LICENSE.txt`)

### winapi-util 0.1.11

- License: Unlicense OR MIT
- Ships in: Windows app
- Authors: Andrew Gallant \<jamslam@gmail.com\>
- Copyright:
  - Copyright (c) 2017 Andrew Gallant
- Texts: [Text 25](#text-25-copying-of-aho-corasick) (`COPYING`), [Text 64](#text-64-mit-license) (`LICENSE-MIT`), [Text 108](#text-108-the-unlicense) (`UNLICENSE`)

### windows 0.62.2

- License: MIT OR Apache-2.0
- Ships in: Windows app
- Copyright:
  - Copyright (c) Microsoft Corporation.
- Texts: [Text 1](#text-1-apache-license-20) (`license-apache-2.0`), [Text 79](#text-79-mit-license) (`license-mit`)

### windows-collections 0.3.2

- License: MIT OR Apache-2.0
- Ships in: Windows app
- Copyright:
  - Copyright (c) Microsoft Corporation.
- Texts: [Text 1](#text-1-apache-license-20) (`license-apache-2.0`), [Text 79](#text-79-mit-license) (`license-mit`)

### windows-core 0.62.2

- License: MIT OR Apache-2.0
- Ships in: Windows app
- Copyright:
  - Copyright (c) Microsoft Corporation.
- Texts: [Text 1](#text-1-apache-license-20) (`license-apache-2.0`), [Text 79](#text-79-mit-license) (`license-mit`)

### windows-future 0.3.2

- License: MIT OR Apache-2.0
- Ships in: Windows app
- Copyright:
  - Copyright (c) Microsoft Corporation.
- Texts: [Text 1](#text-1-apache-license-20) (`license-apache-2.0`), [Text 79](#text-79-mit-license) (`license-mit`)

### windows-link 0.2.1

- License: MIT OR Apache-2.0
- Ships in: Windows app
- Copyright:
  - Copyright (c) Microsoft Corporation.
- Texts: [Text 1](#text-1-apache-license-20) (`license-apache-2.0`), [Text 79](#text-79-mit-license) (`license-mit`)

### windows-numerics 0.3.1

- License: MIT OR Apache-2.0
- Ships in: Windows app
- Copyright:
  - Copyright (c) Microsoft Corporation.
- Texts: [Text 1](#text-1-apache-license-20) (`license-apache-2.0`), [Text 79](#text-79-mit-license) (`license-mit`)

### windows-registry 0.6.1

- License: MIT OR Apache-2.0
- Ships in: Windows app
- Copyright:
  - Copyright (c) Microsoft Corporation.
- Texts: [Text 1](#text-1-apache-license-20) (`license-apache-2.0`), [Text 79](#text-79-mit-license) (`license-mit`)

### windows-result 0.4.1

- License: MIT OR Apache-2.0
- Ships in: Windows app
- Copyright:
  - Copyright (c) Microsoft Corporation.
- Texts: [Text 1](#text-1-apache-license-20) (`license-apache-2.0`), [Text 79](#text-79-mit-license) (`license-mit`)

### windows-strings 0.5.1

- License: MIT OR Apache-2.0
- Ships in: Windows app
- Copyright:
  - Copyright (c) Microsoft Corporation.
- Texts: [Text 1](#text-1-apache-license-20) (`license-apache-2.0`), [Text 79](#text-79-mit-license) (`license-mit`)

### windows-sys 0.52.0

- License: MIT OR Apache-2.0
- Ships in: Windows app
- Authors: Microsoft
- Copyright:
  - Copyright (c) Microsoft Corporation.
- Texts: [Text 1](#text-1-apache-license-20) (`license-apache-2.0`), [Text 79](#text-79-mit-license) (`license-mit`)

### windows-sys 0.61.2

- License: MIT OR Apache-2.0
- Ships in: Windows app
- Copyright:
  - Copyright (c) Microsoft Corporation.
- Texts: [Text 1](#text-1-apache-license-20) (`license-apache-2.0`), [Text 79](#text-79-mit-license) (`license-mit`)

### windows-targets 0.52.6

- License: MIT OR Apache-2.0
- Ships in: Windows app
- Authors: Microsoft
- Copyright:
  - Copyright (c) Microsoft Corporation.
- Texts: [Text 1](#text-1-apache-license-20) (`license-apache-2.0`), [Text 79](#text-79-mit-license) (`license-mit`)

### windows-threading 0.2.1

- License: MIT OR Apache-2.0
- Ships in: Windows app
- Copyright:
  - Copyright (c) Microsoft Corporation.
- Texts: [Text 1](#text-1-apache-license-20) (`license-apache-2.0`), [Text 79](#text-79-mit-license) (`license-mit`)

### windows_x86_64_msvc 0.52.6

- License: MIT OR Apache-2.0
- Ships in: Windows app
- Authors: Microsoft
- Copyright:
  - Copyright (c) Microsoft Corporation.
- Texts: [Text 1](#text-1-apache-license-20) (`license-apache-2.0`), [Text 79](#text-79-mit-license) (`license-mit`)

### winx 0.36.4

- License: Apache-2.0 WITH LLVM-exception
- Ships in: Windows app
- Authors: Jakub Konka \<kubkon@jakubkonka.com\>, Dan Gohman \<dev@sunfishcode.online\>
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE`)

### writeable 0.6.4

- License: Unicode-3.0
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Authors: The ICU4X Project Developers
- Copyright:
  - Copyright © 2020-2024 Unicode, Inc.
- Texts: [Text 109](#text-109-unicode-license-v3) (`LICENSE`)

### wuff 0.2.10

- License: MIT
- Ships in: macOS app, Windows app, Linux app, web UI
- Authors: Nico Burns \<nico@nicoburns.com\>
- Copyright:
  - Copyright (c) 2013-2017 by the WOFF2 Authors.
  - Copyright (c) 2025 by Nico Burns.
- Texts: [Text 63](#text-63-mit-license) (`LICENSE`)

### xml5ever 0.18.1

- License: MIT OR Apache-2.0
- Ships in: macOS app, Windows app, Linux app, web UI
- Authors: The xml5ever project developers
- Copyright:
  - Copyright (c) 2014 The html5ever Project Developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### xmlwriter 0.1.0

- License: MIT
- Ships in: macOS app, Windows app, Linux app
- Authors: Evgeniy Reizner \<razrfalcon@gmail.com\>
- Copyright:
  - Copyright (c) 2019 Reizner Evgeniy
- Texts: [Text 64](#text-64-mit-license) (`LICENSE`)

### yoke 0.8.4

- License: Unicode-3.0
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Authors: Manish Goregaokar \<manishsmail@gmail.com\>
- Copyright:
  - Copyright © 2020-2024 Unicode, Inc.
- Texts: [Text 109](#text-109-unicode-license-v3) (`LICENSE`)

### zerocopy 0.8.63

- License: BSD-2-Clause OR Apache-2.0 OR MIT
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Copyright:
  - Copyright 2023 The Fuchsia Authors
  - Copyright 2019 The Fuchsia Authors.
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 11](#text-11-bsd-2-clause-license) (`LICENSE-BSD`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### zerofrom 0.1.8

- License: Unicode-3.0
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Authors: The ICU4X Project Developers
- Copyright:
  - Copyright © 2020-2024 Unicode, Inc.
- Texts: [Text 109](#text-109-unicode-license-v3) (`LICENSE`)

### zeroize 1.9.1

- License: Apache-2.0 OR MIT
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: The RustCrypto Project Developers
- Copyright:
  - Copyright (c) 2018-2026 The RustCrypto Project Developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### zerotrie 0.2.5

- License: Unicode-3.0
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Authors: The ICU4X Project Developers
- Copyright:
  - Copyright © 2020-2024 Unicode, Inc.
- Texts: [Text 109](#text-109-unicode-license-v3) (`LICENSE`)

### zerovec 0.11.9

- License: Unicode-3.0
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Authors: The ICU4X Project Developers
- Copyright:
  - Copyright © 2020-2024 Unicode, Inc.
- Texts: [Text 109](#text-109-unicode-license-v3) (`LICENSE`)

### zip 9.8.1

- License: MIT
- Ships in: macOS app, Windows app, Linux app
- Authors: Mathijs van de Nes \<git@mathijs.vd-nes.nl\>, Marli Frost \<marli@frost.red\>, Ryan Levick \<ryan.levick@gmail.com\>, Chris Hennick \<hennickc@amazon.com\>
- Copyright:
  - Copyright (c) 2014 Mathijs van de Nes
- Texts: [Text 64](#text-64-mit-license) (`LICENSE`)

### zlib-rs 0.6.8

- License: Zlib
- Ships in: macOS app, Windows app, Linux app
- Copyright:
  - (C) 2024 Trifecta Tech Foundation
- Texts: [Text 112](#text-112-zlib-license) (`LICENSE`)

### zmij 1.0.23

- License: MIT
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Authors: David Tolnay \<dtolnay@gmail.com\>
- Texts: [Text 63](#text-63-mit-license) (`LICENSE-MIT`)

### zopfli 0.8.4

- License: Apache-2.0
- Ships in: macOS app, Windows app, Linux app
- Copyright:
  - Copyright 2011 Google Inc.
- Texts: [Text 1](#text-1-apache-license-20) (`COPYING`)

### zstd 0.13.5

- License: BSD-3-Clause
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Alexandre Bury \<alexandre.bury@gmail.com\>
- Copyright:
  - Copyright (c) 2026, Alexandre Bury
- Texts: [Text 19](#text-19-bsd-3-clause-license) (`LICENSE`)

### zstd 0.14.4

- License: BSD-3-Clause
- Ships in: macOS app, Windows app, Linux app, web UI
- Authors: Alexandre Bury \<alexandre.bury@gmail.com\>
- Copyright:
  - Copyright (c) 2026, Alexandre Bury
- Texts: [Text 19](#text-19-bsd-3-clause-license) (`LICENSE`)

### zstd-safe 7.4.1

- License: BSD-3-Clause
- Ships in: Docker image, macOS app, Windows app, Linux app
- Authors: Alexandre Bury \<alexandre.bury@gmail.com\>
- Copyright:
  - Copyright (c) 2026, Alexandre Bury
- Texts: [Text 19](#text-19-bsd-3-clause-license) (`LICENSE`)

### zstd-safe 8.3.0

- License: BSD-3-Clause
- Ships in: macOS app, Windows app, Linux app, web UI
- Authors: Alexandre Bury \<alexandre.bury@gmail.com\>
- Copyright:
  - Copyright (c) 2026, Alexandre Bury
- Texts: [Text 19](#text-19-bsd-3-clause-license) (`LICENSE`)

### zstd-sys 2.1.3+zstd.1.5.7

- License: BSD-3-Clause AND BSD-2-Clause
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Authors: Alexandre Bury \<alexandre.bury@gmail.com\>
- Copyright:
  - Copyright (c) 2026, Alexandre Bury
  - Copyright (C) 2013-2016, Yann Collet.
  - Copyright (c) Meta Platforms, Inc. and affiliates. All rights reserved.
- Texts: [Text 12](#text-12-bsd-2-clause-license) (`LICENSE.BSD-2-Clause`), [Text 19](#text-19-bsd-3-clause-license) (`LICENSE`), [Text 20](#text-20-bsd-3-clause-license) (`LICENSE.BSD-3-Clause`), [Text 21](#text-21-bsd-3-clause-license) (`zstd/LICENSE`)

### zune-core 0.5.3

- License: MIT OR Apache-2.0 OR Zlib
- Ships in: macOS app, Windows app, Linux app
- Copyright:
  - Copyright (c) zune-image developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 66](#text-66-mit-license) (`LICENSE-MIT`), [Text 114](#text-114-zlib-license) (`LICENSE-ZLIB`)

### zune-jpeg 0.5.15

- License: MIT OR Apache-2.0 OR Zlib
- Ships in: macOS app, Windows app, Linux app
- Authors: caleb \<etemesicaleb@gmail.com\>
- Copyright:
  - Copyright (c) zune-image developers
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-APACHE`), [Text 66](#text-66-mit-license) (`LICENSE-MIT`), [Text 114](#text-114-zlib-license) (`LICENSE-ZLIB`)

## Other third-party material

### Rust standard library

- License: (Apache-2.0 OR MIT) AND Unicode-3.0
- Ships in: Docker image, macOS app, Windows app, Linux app, web UI
- Where: std, core, alloc and the crates they link, compiled into every Rust program: the server, the mock, the app's executable and the WebAssembly module
- Source: <https://github.com/rust-lang/rust/tree/master/library>
- Copyright:
  - Copyright (c) The Rust Project Developers (see https://thanks.rust-lang.org)
  - Copyright 1991-2024 Unicode, Inc (library/core/src/unicode)
  - Copyright 2014 Alex Crichton (library/backtrace)
  - Copyright 2019 The Crossbeam Project Developers (library/std/src/sync/mpmc)
  - Copyright 2003-2019 University of Illinois at Urbana-Champaign (code from LLVM)
  - Copyright (c) 2016-2018 The gimli Developers (addr2line)
  - Copyright (C) Jonas Schievink \<jonasschievink@gmail.com\> (adler2)
  - Copyright (c) 2014 Alex Crichton (cfg-if, dlmalloc, rustc-demangle)
  - Copyright (c) 2015 The Rust Project Developers (gimli)
  - Copyright (c) 2016 Amanieu d'Antras (hashbrown)
  - Copyright (c) 2015 Andrew Gallant (memchr)
  - Copyright 2013-2014 RAD Game Tools and Valve Software (miniz\_oxide)
  - Copyright 2010-2014 Rich Geldreich and Tenacious Software LLC (miniz\_oxide)
  - Copyright (c) 2017 Frommi (miniz\_oxide)
  - Copyright (c) 2017-2024 oyvindln (miniz\_oxide)
  - Copyright (c) 2015 The Gimli Developers (object)
- Note: The Rust toolchain that builds each binary keeps the full notice in share/doc/rust/COPYRIGHT-library.html; the code from LLVM in it is under Apache-2.0 WITH LLVM-exception, which asks for no notice in compiled programs.
- Texts: [Text 1](#text-1-apache-license-20) (`standard Apache-2.0 text`), [Text 66](#text-66-mit-license) (`standard MIT text`), [Text 89](#text-89-notice-of-rust-standard-library) (`library-COPYRIGHT.txt`), [Text 111](#text-111-unicode-license-v3) (`standard Unicode-3.0 text`)

### Inter (font)

- License: OFL-1.1
- Ships in: macOS app, Windows app, Linux app, web UI
- Where: app/assets/fonts/Inter-\*.ttf, InterDisplay-SemiBold.ttf
- Source: <https://github.com/rsms/inter>
- Copyright:
  - Copyright (c) 2016 The Inter Project Authors (https://github.com/rsms/inter)
- Texts: [Text 94](#text-94-sil-open-font-license-11) (`Inter-LICENSE.txt`)

### Roboto Mono (font)

- License: OFL-1.1
- Ships in: macOS app, Windows app, Linux app, web UI
- Where: app/assets/fonts/RobotoMono-Regular.ttf
- Source: <https://github.com/googlefonts/robotomono>
- Copyright:
  - Copyright 2015 The Roboto Mono Project Authors (https://github.com/googlefonts/robotomono)
- Texts: [Text 96](#text-96-sil-open-font-license-11) (`RobotoMono-LICENSE.txt`)

### Lucide (icons)

- License: ISC AND MIT
- Ships in: macOS app, Windows app, Linux app, web UI
- Where: app/assets/icons/\*.svg
- Source: <https://github.com/lucide-icons/lucide>
- Copyright:
  - Copyright (c) 2026 Lucide Icons and Contributors
  - Copyright (c) 2013-present Cole Bemis
- Texts: [Text 106](#text-106-several-licenses-isc-license-mit-license) (`LICENSE.txt`)

### acorn 8.19.0 (JavaScript)

- License: MIT
- Ships in: Docker image, macOS app, Windows app, Linux app
- Where: crates/codemode/js/acorn.js (see crates/codemode/js/NOTICE.md)
- Source: <https://github.com/acornjs/acorn>
- Copyright:
  - Copyright (C) 2012-2022 by various contributors (see AUTHORS)
- Texts: [Text 66](#text-66-mit-license) (`LICENSE-acorn`)

### Cloudflare Code Mode 0.5.6 (JavaScript, modified)

- License: MIT
- Ships in: Docker image, macOS app, Windows app, Linux app
- Where: crates/codemode/js/cloudflare-codemode.js, cloudflare-runtime.js (see crates/codemode/js/NOTICE.md)
- Source: <https://github.com/cloudflare/agents>
- Copyright:
  - Copyright (c) 2025 Cloudflare, Inc.
- Texts: [Text 69](#text-69-mit-license) (`LICENSE-cloudflare`)

### V8 (JSON error messages, rewritten in JavaScript)

- License: BSD-3-Clause
- Ships in: Docker image, macOS app, Windows app, Linux app
- Where: crates/codemode/js/v8-json.js (see crates/codemode/js/NOTICE.md)
- Source: <https://v8.dev>
- Copyright:
  - Copyright 2014, the V8 project authors. All rights reserved.
- Texts: [Text 18](#text-18-bsd-3-clause-license) (`LICENSE-v8`)

### OpenAI Codex CLI (Seatbelt profile, modified)

- License: Apache-2.0
- Ships in: macOS app
- Where: crates/shell/src/macos/profile.sbpl and the network rules in crates/shell/src/macos/mod.rs (see crates/shell/NOTICE.md)
- Source: <https://github.com/openai/codex>
- Copyright:
  - Copyright 2025 OpenAI
- Note: Codex's NOTICE file reads: "OpenAI Codex, Copyright 2025 OpenAI".
- Texts: [Text 1](#text-1-apache-license-20) (`LICENSE-codex`)

### KaTeX font metrics and symbols (in ratex-font)

- License: MIT
- Ships in: macOS app, Windows app, Linux app, web UI
- Where: ratex-font's src/data/metrics\_data.rs and symbols\_data.rs, generated from KaTeX's fontMetricsData.js and symbols.ts
- Source: <https://github.com/KaTeX/KaTeX>
- Copyright:
  - Copyright (c) 2013-2020 Khan Academy and other contributors
- Texts: [Text 64](#text-64-mit-license) (`KaTeX-LICENSE`)

### mhchem 3.3.0 (in ratex-parser)

- License: Apache-2.0 AND MIT
- Ships in: macOS app, Windows app, Linux app, web UI
- Where: ratex-parser's src/mhchem (the \`\\ce\` and \`\\pu\` commands): a port to Rust of KaTeX's mhchem (contrib/mhchem/mhchem.js), with data/machines.json and data/patterns\_regex.json generated from it
- Source: <https://github.com/KaTeX/KaTeX>
- Copyright:
  - Copyright (c) 2011-2015 The MathJax Consortium
  - Copyright (c) 2015-2018 Martin Hensel
  - Copyright (c) 2013-2020 Khan Academy and other contributors (KaTeX's changes, MIT)
- Texts: [Text 1](#text-1-apache-license-20) (`standard Apache-2.0 text`), [Text 64](#text-64-mit-license) (`KaTeX-LICENSE`), [Text 91](#text-91-notice-of-mhchem-330-in-ratex-parser) (`mhchem-NOTICE.txt`)

### AppImage runtime (type2-runtime 20251108)

- License: MIT
- Ships in: Linux AppImage
- Where: the start of the AppImage file: runtime-x86\_64 of type2-runtime's release 20251108 (commit dd6cebe), which app/packaging/linux/build-appimage.sh downloads, checks and gives appimagetool
- Source: <https://github.com/AppImage/type2-runtime/tree/20251108>
- Copyright:
  - Copyright (c) 2004-23 probonopd
- Texts: [Text 65](#text-65-mit-license) (`runtime-LICENSE`)

### musl libc 1.2.5 (in the AppImage runtime)

- License: MIT
- Ships in: Linux AppImage
- Where: linked statically into the AppImage runtime (Alpine 3.21's musl)
- Source: <https://musl.libc.org>
- Copyright:
  - Copyright © 2005-2020 Rich Felker, et al.
  - Copyright © 1993,2004 Sun Microsystems or
  - Copyright © 2003-2011 David Schultz or
  - Copyright © 2003-2009 Steven G. Kargl or
  - Copyright © 2003-2009 Bruce D. Evans or
  - Copyright © 2008 Stephen L. Moshier or
  - Copyright © 2017-2018 Arm Limited
  - Copyright © 1999-2019, Arm Limited.
  - Copyright © 1994 David Burren. It is licensed under a BSD license.
- Texts: [Text 74](#text-74-mit-license) (`musl-COPYRIGHT`)

### libfuse 3.15.0 (in the AppImage runtime, modified)

- License: LGPL-2.1
- Ships in: Linux AppImage
- Where: linked statically into the AppImage runtime: built from fuse-3.15.0.tar.xz with type2-runtime's patch patches/libfuse/mount.c.diff
- Source: <https://github.com/libfuse/libfuse/releases/tag/fuse-3.15.0>
- Copyright:
  - Copyright (C) 2001-2007 Miklos Szeredi \<miklos@szeredi.hu\>
  - Copyright (C) 2001-2008 Miklos Szeredi \<miklos@szeredi.hu\>
  - Copyright (C) 2007 Miklos Szeredi \<miklos@szeredi.hu\>
  - Copyright (C) 2010 Miklos Szeredi \<miklos@szeredi.hu\>
  - Copyright (C) 2008-2009 SUSE Linux Products GmbH
  - Copyright (C) 2008-2009 Tejun Heo \<tj@kernel.org\>
  - Copyright (C) 2019 Red Hat, Inc.
  - Copyright (C) 2023 Giulio Benetti \<giulio.benetti@benettiengineering.com\>
- Note: Each release of Stellarator on GitHub carries, beside the AppImage, Stellarator\_\<version\>\_AppImage-runtime-source.tar.gz: the source of libfuse 3.15.0 (fuse-3.15.0.tar.xz as published) and the source of the runtime at type2-runtime's tag 20251108 (commit dd6cebedcbddde9c82f89b011e8e1d40b6e43868), whose scripts apply the patch and build the runtime again, with a changed libfuse if you like. The copyright lines are those of libfuse's lib/ and include/ files.
- Texts: [Text 49](#text-49-gnu-lesser-general-public-license-21) (`libfuse-LGPL2.txt`)

### squashfuse 0.5.2 (in the AppImage runtime)

- License: BSD-2-Clause
- Ships in: Linux AppImage
- Where: linked statically into the AppImage runtime
- Source: <https://github.com/vasi/squashfuse>
- Copyright:
  - Copyright (c) 2012 Dave Vasilevsky \<dave@vasilevsky.ca\>
- Texts: [Text 7](#text-7-bsd-2-clause-license) (`squashfuse-LICENSE`)

### zstd 1.5.6 (in the AppImage runtime)

- License: BSD-3-Clause
- Ships in: Linux AppImage
- Where: linked statically into the AppImage runtime (Alpine 3.21's zstd-static)
- Source: <https://github.com/facebook/zstd>
- Copyright:
  - Copyright (c) Meta Platforms, Inc. and affiliates. All rights reserved.
- Texts: [Text 21](#text-21-bsd-3-clause-license) (`zstd-LICENSE`)

### zlib 1.3.1 (in the AppImage runtime)

- License: Zlib
- Ships in: Linux AppImage
- Where: linked statically into the AppImage runtime (Alpine 3.21's zlib-static)
- Source: <https://zlib.net>
- Copyright:
  - (C) 1995-2022 Jean-loup Gailly and Mark Adler
- Texts: [Text 113](#text-113-zlib-license) (`zlib-LICENSE`)

### mimalloc 2.1.7 (in the AppImage runtime)

- License: MIT
- Ships in: Linux AppImage
- Where: linked statically into the AppImage runtime (Alpine 3.21's mimalloc2)
- Source: <https://github.com/microsoft/mimalloc>
- Copyright:
  - Copyright (c) 2018-2021 Microsoft Corporation, Daan Leijen
- Texts: [Text 66](#text-66-mit-license) (`mimalloc-LICENSE`)

### Inno Setup

- License: Inno Setup License
- Ships in: Windows setup.exe
- Where: the installer and uninstaller code in Stellarator\_\<version\>\_x64-setup.exe (\`nsh package --target windows\`)
- Source: <https://jrsoftware.org/isinfo.php>
- Copyright:
  - Copyright (C) 1997-2026 Jordan Russell. All rights reserved.
  - Portions Copyright (C) 2000-2026 Martijn Laan. All rights reserved.
- Texts: [Text 54](#text-54-inno-setup-license) (`inno-setup-license.txt`)

## Standard and supplied texts

These packages ship no license text, or none for part of their license. The texts used for them:

| Package | License | Text used |
| --- | --- | --- |
| alloc-stdlib 0.2.4 | BSD-3-Clause | No license file of its own in the package: LICENSE of github.com/dropbox/rust-alloc-no-stdlib at commit ae42d22, which it was published from. |
| block2 0.6.2 | MIT | No license file of its own in the package: LICENSE.md of github.com/madsmtm/objc2 at commit b4167b5, which it was published from. No MIT text in the package: the standard text, with its authors (Cargo.toml) as the copyright holder: neither the package nor its source files name one. |
| dispatch2 0.3.1 | Zlib OR Apache-2.0 OR MIT | No license file of its own in the package: LICENSE.md of github.com/madsmtm/objc2 at commit 8852b42, which it was published from. No MIT text in the package: the standard text, with its authors (Cargo.toml) as the copyright holder: neither the package nor its source files name one. |
| flatbuffers 24.12.23 | Apache-2.0 | No Apache-2.0 text in the package: the standard text, with the copyright lines of its source files' headers. |
| gpu-descriptor 0.3.2 | MIT OR Apache-2.0 | No license file of its own in the package: COPYING and license/MIT of github.com/zakarumych/gpu-descriptor at commit bb28b4e, which it was published from. |
| gpu-descriptor-types 0.2.0 | MIT OR Apache-2.0 | No license file of its own in the package: COPYING and license/MIT of github.com/zakarumych/gpu-descriptor at commit 9f2fb95, which it was published from. |
| hexf-parse 0.2.1 | CC0-1.0 | No CC0-1.0 text in the package: the standard text; the license asks for no copyright notice. |
| mac 0.1.1 | MIT/Apache-2.0 | No MIT text in the package: the standard text, with its authors (Cargo.toml) as the copyright holder: neither the package nor its source files name one. |
| nsh-base 0.6.1 | Apache-2.0 | nsh's crates ship no license file: this is LICENSE-APACHE of the nsh 0.6.1 distribution. |
| nsh-core 0.6.1 | Apache-2.0 | nsh's crates ship no license file: this is LICENSE-APACHE of the nsh 0.6.1 distribution. |
| nsh-engine 0.6.1 | Apache-2.0 | nsh's crates ship no license file: this is LICENSE-APACHE of the nsh 0.6.1 distribution. |
| nsh-linux-app 0.6.1 | Apache-2.0 | nsh's crates ship no license file: this is LICENSE-APACHE of the nsh 0.6.1 distribution. |
| nsh-macos-app 0.6.1 | Apache-2.0 | nsh's crates ship no license file: this is LICENSE-APACHE of the nsh 0.6.1 distribution. |
| nsh-platform-apple 0.6.1 | Apache-2.0 | nsh's crates ship no license file: this is LICENSE-APACHE of the nsh 0.6.1 distribution. |
| nsh-platform-linux 0.6.1 | Apache-2.0 | nsh's crates ship no license file: this is LICENSE-APACHE of the nsh 0.6.1 distribution. |
| nsh-platform-macos 0.6.1 | Apache-2.0 | nsh's crates ship no license file: this is LICENSE-APACHE of the nsh 0.6.1 distribution. |
| nsh-platform-web 0.6.1 | Apache-2.0 | nsh's crates ship no license file: this is LICENSE-APACHE of the nsh 0.6.1 distribution. |
| nsh-platform-windows 0.6.1 | Apache-2.0 | nsh's crates ship no license file: this is LICENSE-APACHE of the nsh 0.6.1 distribution. |
| nsh-updater 0.6.1 | Apache-2.0 | nsh's crates ship no license file: this is LICENSE-APACHE of the nsh 0.6.1 distribution. |
| nsh-windows-app 0.6.1 | Apache-2.0 | nsh's crates ship no license file: this is LICENSE-APACHE of the nsh 0.6.1 distribution. |
| objc2 0.6.5 | MIT | No license file of its own in the package: LICENSE.md of github.com/madsmtm/objc2 at commit d7d2fa2, which it was published from. No MIT text in the package: the standard text, with its authors (Cargo.toml) as the copyright holder: neither the package nor its source files name one. |
| objc2-app-kit 0.3.2 | Zlib OR Apache-2.0 OR MIT | No license file of its own in the package: LICENSE.md of github.com/madsmtm/objc2 at commit 7b1abfd, which it was published from. No MIT text in the package: the standard text, with the authors of its repository as the copyright holder: neither the package, its source files nor its Cargo.toml name one. |
| objc2-core-foundation 0.3.2 | Zlib OR Apache-2.0 OR MIT | No license file of its own in the package: LICENSE.md of github.com/madsmtm/objc2 at commit 7b1abfd, which it was published from. No MIT text in the package: the standard text, with the authors of its repository as the copyright holder: neither the package, its source files nor its Cargo.toml name one. |
| objc2-core-graphics 0.3.2 | Zlib OR Apache-2.0 OR MIT | No license file of its own in the package: LICENSE.md of github.com/madsmtm/objc2 at commit 7b1abfd, which it was published from. No MIT text in the package: the standard text, with the authors of its repository as the copyright holder: neither the package, its source files nor its Cargo.toml name one. |
| objc2-core-text 0.3.2 | Zlib OR Apache-2.0 OR MIT | No license file of its own in the package: LICENSE.md of github.com/madsmtm/objc2 at commit 7b1abfd, which it was published from. No MIT text in the package: the standard text, with the authors of its repository as the copyright holder: neither the package, its source files nor its Cargo.toml name one. |
| objc2-encode 4.1.0 | MIT | No license file of its own in the package: LICENSE.md of github.com/madsmtm/objc2 at commit 8d214f5, which it was published from. No MIT text in the package: the standard text, with its authors (Cargo.toml) as the copyright holder: neither the package nor its source files name one. |
| objc2-foundation 0.3.2 | MIT | No license file of its own in the package: LICENSE.md of github.com/madsmtm/objc2 at commit 7b1abfd, which it was published from. No MIT text in the package: the standard text, with the authors of its repository as the copyright holder: neither the package, its source files nor its Cargo.toml name one. |
| objc2-image-io 0.3.2 | Zlib OR Apache-2.0 OR MIT | No license file of its own in the package: LICENSE.md of github.com/madsmtm/objc2 at commit 7b1abfd, which it was published from. No MIT text in the package: the standard text, with the authors of its repository as the copyright holder: neither the package, its source files nor its Cargo.toml name one. |
| objc2-io-kit 0.3.2 | Zlib OR Apache-2.0 OR MIT | No license file of its own in the package: LICENSE.md of github.com/madsmtm/objc2 at commit 7b1abfd, which it was published from. No MIT text in the package: the standard text, with the authors of its repository as the copyright holder: neither the package, its source files nor its Cargo.toml name one. |
| objc2-io-surface 0.3.2 | Zlib OR Apache-2.0 OR MIT | No license file of its own in the package: LICENSE.md of github.com/madsmtm/objc2 at commit 7b1abfd, which it was published from. No MIT text in the package: the standard text, with the authors of its repository as the copyright holder: neither the package, its source files nor its Cargo.toml name one. |
| objc2-metal 0.3.2 | Zlib OR Apache-2.0 OR MIT | No license file of its own in the package: LICENSE.md of github.com/madsmtm/objc2 at commit 7b1abfd, which it was published from. No MIT text in the package: the standard text, with the authors of its repository as the copyright holder: neither the package, its source files nor its Cargo.toml name one. |
| objc2-quartz-core 0.3.2 | Zlib OR Apache-2.0 OR MIT | No license file of its own in the package: LICENSE.md of github.com/madsmtm/objc2 at commit 7b1abfd, which it was published from. No MIT text in the package: the standard text, with the authors of its repository as the copyright holder: neither the package, its source files nor its Cargo.toml name one. |
| profiling 1.0.18 | MIT OR Apache-2.0 | No license file of its own in the package: LICENSE-MIT of github.com/aclysma/profiling at commit 8271551, which it was published from. |
| ratex-font 0.1.16 | MIT | No license file of its own in the package: LICENSE of github.com/erweixin/RaTeX at commit 9085bdd, which it was published from. |
| ratex-layout 0.1.16 | MIT | No license file of its own in the package: LICENSE of github.com/erweixin/RaTeX at commit 9085bdd, which it was published from. |
| ratex-lexer 0.1.16 | MIT | No license file of its own in the package: LICENSE of github.com/erweixin/RaTeX at commit 9085bdd, which it was published from. |
| ratex-parser 0.1.16 | MIT | No license file of its own in the package: LICENSE of github.com/erweixin/RaTeX at commit 9085bdd, which it was published from. |
| ratex-types 0.1.16 | MIT | No license file of its own in the package: LICENSE of github.com/erweixin/RaTeX at commit 9085bdd, which it was published from. |
| rquickjs-core 0.14.0 | MIT | No license file of its own in the package: LICENSE of github.com/DelSkayn/rquickjs at commit d7ef5ee, which it was published from. |
| rquickjs-sys 0.14.0 | MIT | No license file of its own in the package: LICENSE of github.com/DelSkayn/rquickjs at commit d7ef5ee, which it was published from. |
| rust-i18n-support 4.2.4 | MIT | No license file of its own in the package: LICENSE of github.com/longbridge/rust-i18n at commit 5f3ea5b, which it was published from. |
| spirv 0.4.0+sdk-1.4.341.0 | Apache-2.0 | No Apache-2.0 text in the package: the standard text, with its authors (Cargo.toml) as the copyright holder: neither the package nor its source files name one. |
| taffy 0.15.1 | MIT | No license file of its own in the package: LICENSE of github.com/DioxusLabs/taffy at commit 0064bd5, which it was published from. |
| thrift 0.17.0 | Apache-2.0 | No license file of its own in the package: NOTICE of github.com/apache/thrift at commit 60655d2, which it was published from. No Apache-2.0 text in the package: the standard text, with the copyright lines of those files. |
| wuff 0.2.10 | MIT | No license file of its own in the package: LICENSE of github.com/nicoburns/wuff at commit 0bb77cb, which it was published from. |

## Files left out

License files in packages that are not part of what ships:

- `libsqlite3-sys` 0.30.1: `sqlcipher/LICENSE`. SQLCipher is built only with the `bundled-sqlcipher` feature; Stellarator builds SQLite (`bundled`).
- `rquickjs-sys` 0.14.0: `vendor/wasi-libc/NOTICE.md`. wasi-libc is built only for WebAssembly; QuickJS ships in the server, which is built for Linux, macOS and Windows.
- `zstd-sys` 2.1.3+zstd.1.5.7: `zstd/COPYING`. zstd is dual-licensed, BSD or GPL-2.0; it is used under the BSD license (zstd/LICENSE).

## License texts

### Text 1: Apache License 2.0

Used by: adler2 2.0.1, ahash 0.8.12, allocator-api2 0.2.21, ambient-authority 0.0.2, anstream 1.0.0, anstyle 1.0.14, anstyle-parse 1.0.0, anstyle-query 1.1.5, anstyle-wincon 3.0.11, anyhow 1.0.104, arc-swap 1.9.5, arrayvec 0.7.8, arrow-array 54.3.1, arrow-buffer 54.3.1, arrow-cast 54.3.1, arrow-data 54.3.1, arrow-ipc 54.3.1, arrow-json 54.3.1, arrow-schema 54.3.1, arrow-select 54.3.1, async-compression 0.4.52, atomic-waker 1.1.2, atomic\_refcell 0.1.14, base64 0.22.1, base64 0.23.1, bit-set 0.8.0, bit-set 0.9.1, bit-vec 0.8.0, bit-vec 0.9.1, bitflags 1.3.2, bitflags 2.13.2, block-buffer 0.10.4, block-buffer 0.12.1, bstr 1.13.1, bumpalo 3.20.4, bytemuck 1.25.2, cap-primitives 4.0.3, cap-std 4.0.3, cfg-if 1.0.5, chacha20 0.10.2, codespan-reporting 0.13.1, colorchoice 1.0.5, compression-codecs 0.4.47, compression-core 0.4.34, const-oid 0.10.3, constant\_time\_eq 0.6.1, core-foundation 0.10.1, core-foundation 0.9.4, core-foundation-sys 0.8.7, core\_detect 1.0.0, cpufeatures 0.2.17, cpufeatures 0.3.1, crc 3.4.0, crc-catalog 2.5.0, crc32fast 1.5.5, crossbeam-channel 0.5.17, crossbeam-queue 0.3.14, crossbeam-utils 0.8.23, crypto-common 0.1.7, crypto-common 0.2.2, data-url 0.3.2, digest 0.10.7, digest 0.11.3, dyn-clone 1.0.20, ed25519 2.2.3, either 1.19.0, encoding\_rs 0.8.44, env\_filter 2.1.0, env\_logger 0.11.12, equivalent 1.0.3, errno 0.3.15, event-listener 5.4.2, fastrand 2.5.0, fdeflate 0.3.7, field-offset 0.3.6, filetime 0.2.30, flatbuffers 24.12.23, flate2 1.1.11, flume 0.11.1, fnv 1.0.7, form\_urlencoded 1.2.2, fs-set-times 0.20.3, futf 0.1.5, futures 0.3.34, futures-channel 0.3.34, futures-core 0.3.34, futures-executor 0.3.34, futures-intrusive 0.5.0, futures-io 0.3.34, futures-sink 0.3.34, futures-task 0.3.34, futures-util 0.3.34, getrandom 0.2.17, getrandom 0.3.4, getrandom 0.4.3, gif 0.14.2, glow 0.17.0, glutin\_wgl\_sys 0.6.1, gpu-allocator 0.28.0, gstreamer 0.25.4, gstreamer-app 0.25.2, gstreamer-audio 0.25.4, gstreamer-base 0.25.4, half 2.7.1, hashbrown 0.15.5, hashbrown 0.16.1, hashbrown 0.17.1, hashlink 0.10.0, html5ever 0.27.0, http 1.5.0, httparse 1.10.1, httpdate 1.0.3, hybrid-array 0.4.15, hyper-rustls 0.27.10, iana-time-zone 0.1.65, idna 1.1.0, idna\_adapter 1.2.2, image 0.25.10, image-webp 0.2.4, imara-diff 0.2.0, indexmap 2.14.2, io-extras 0.19.0, io-lifetimes 2.0.4, io-lifetimes 3.0.1, ipnet 2.12.2, is\_terminal\_polyfill 1.70.2, itertools 0.15.0, itoa 1.0.19, khronos-egl 6.0.0, kstring 2.0.5, kurbo 0.13.1, lazy\_static 1.5.1, lexical-core 1.0.6, lexical-parse-float 1.0.6, lexical-parse-integer 1.0.6, lexical-util 1.0.7, lexical-write-float 1.0.6, lexical-write-integer 1.0.6, libc 0.2.191, linux-raw-sys 0.12.1, lock\_api 0.4.14, log 0.4.35, markup5ever 0.12.1, markup5ever\_rcdom 0.3.0, maybe-owned 0.3.4, memmap2 0.9.12, mime 0.3.18, miniz\_oxide 0.8.9, miniz\_oxide 0.9.1, moxcms 0.8.1, naga 29.0.4, num 0.4.3, num-bigint 0.4.8, num-complex 0.4.6, num-integer 0.1.47, num-iter 0.1.46, num-rational 0.4.2, num-traits 0.2.19, once\_cell 1.21.4, once\_cell\_polyfill 1.70.2, openssl-probe 0.2.2, option-operations 0.6.1, parking 2.2.1, parking\_lot 0.12.5, parking\_lot\_core 0.9.12, parquet 54.3.1, percent-encoding 2.3.2, pin-project-lite 0.2.17, png 0.17.16, png 0.18.1, pollster 0.4.0, polycool 0.4.0, ppv-lite86 0.2.21, presser 0.3.1, process-wrap 10.0.1, pxfm 0.1.30, quick-error 2.0.1, rand 0.10.4, rand 0.9.5, rand\_chacha 0.9.0, rand\_core 0.10.1, rand\_core 0.9.5, range-alloc 0.1.5, raw-window-handle 0.6.2, raw-window-metal 1.1.0, ref-cast 1.0.27, regex 1.13.1, regex-automata 0.4.18, regex-lite 0.1.9, regex-syntax 0.8.11, relative-path 2.0.3, renderdoc-sys 1.1.0, reqwest 0.13.5, resvg 0.46.0, ring 0.17.14, roxmltree 0.20.0, roxmltree 0.21.2, rustc-hash 1.1.0, rustc-hash 2.1.3, rustix 1.1.6, rustix-linux-procfs 0.1.1, rustls 0.23.46, rustls-native-certs 0.8.5, rustls-pki-types 1.16.0, rustls-platform-verifier 0.7.1, ryu 1.0.23, scopeguard 1.2.0, security-framework 3.7.0, security-framework-sys 2.17.0, semver 1.0.28, serde 1.0.229, serde\_core 1.0.229, serde\_json 1.0.154, serde\_path\_to\_error 0.1.20, serde\_urlencoded 0.7.1, sha1 0.10.7, sha2 0.10.9, sha2 0.11.1, signal-hook-registry 1.4.8, signature 2.2.0, simdutf8 0.1.5, simplecss 0.2.2, siphasher 1.0.4, smallvec 1.16.5, socket2 0.6.5, spirv 0.4.0+sdk-1.4.341.0, sqlx 0.8.6, sqlx-core 0.8.6, sqlx-sqlite 0.8.6, sse-stream 0.2.6, stable\_deref\_trait 1.2.1, static\_assertions 1.1.0, str\_indices 0.4.4, string\_cache 0.8.9, svgtypes 0.16.2, sync\_wrapper 1.0.2, system-configuration 0.7.0, system-configuration-sys 0.6.0, tar 0.4.46, tendril 0.4.3, thiserror 1.0.69, thiserror 2.0.21, thread\_local 1.1.10, thrift 0.17.0, tinyvec 1.13.3, tokio-rustls 0.26.6, triomphe 0.1.17, ttf-parser 0.25.1, tungstenite 0.28.0, two-face 0.4.5, typed-path 0.13.0, typenum 1.20.1, unicase 2.10.0, unicode-bidi 0.3.18, unicode-bidi-mirroring 0.4.0, unicode-ccc 0.4.0, unicode-general-category 1.1.0, unicode-id 0.3.7, unicode-ident 1.0.27, unicode-linebreak 0.1.5, unicode-normalization 0.1.26, unicode-properties 0.1.5, unicode-script 0.5.9, unicode-segmentation 1.13.3, unicode-vo 0.1.0, unicode-width 0.2.3, ureq 3.5.2, ureq-proto 0.7.1, url 2.5.8, usvg 0.46.0, utf-8 0.7.6, utf8-zero 0.8.1, utf8\_iter 1.1.0, utf8parse 0.2.2, utf\_types 1.0.0, uuid 1.29.3, vte 0.15.0, weezl 0.1.12, wgpu 29.0.4, wgpu-core 29.0.4, wgpu-core-deps-apple 29.0.4, wgpu-core-deps-windows-linux-android 29.0.4, wgpu-hal 29.0.4, wgpu-naga-bridge 29.0.4, wgpu-types 29.0.4, windows 0.62.2, windows-collections 0.3.2, windows-core 0.62.2, windows-future 0.3.2, windows-link 0.2.1, windows-numerics 0.3.1, windows-registry 0.6.1, windows-result 0.4.1, windows-strings 0.5.1, windows-sys 0.52.0, windows-sys 0.61.2, windows-targets 0.52.6, windows-threading 0.2.1, windows\_x86\_64\_msvc 0.52.6, winx 0.36.4, xml5ever 0.18.1, zerocopy 0.8.63, zeroize 1.9.1, zopfli 0.8.4, zune-core 0.5.3, zune-jpeg 0.5.15, Rust standard library, OpenAI Codex CLI (Seatbelt profile, modified), mhchem 3.3.0 (in ratex-parser)

````text
                              Apache License
                        Version 2.0, January 2004
                     http://www.apache.org/licenses/

TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION

1. Definitions.

   "License" shall mean the terms and conditions for use, reproduction,
   and distribution as defined by Sections 1 through 9 of this document.

   "Licensor" shall mean the copyright owner or entity authorized by
   the copyright owner that is granting the License.

   "Legal Entity" shall mean the union of the acting entity and all
   other entities that control, are controlled by, or are under common
   control with that entity. For the purposes of this definition,
   "control" means (i) the power, direct or indirect, to cause the
   direction or management of such entity, whether by contract or
   otherwise, or (ii) ownership of fifty percent (50%) or more of the
   outstanding shares, or (iii) beneficial ownership of such entity.

   "You" (or "Your") shall mean an individual or Legal Entity
   exercising permissions granted by this License.

   "Source" form shall mean the preferred form for making modifications,
   including but not limited to software source code, documentation
   source, and configuration files.

   "Object" form shall mean any form resulting from mechanical
   transformation or translation of a Source form, including but
   not limited to compiled object code, generated documentation,
   and conversions to other media types.

   "Work" shall mean the work of authorship, whether in Source or
   Object form, made available under the License, as indicated by a
   copyright notice that is included in or attached to the work
   (an example is provided in the Appendix below).

   "Derivative Works" shall mean any work, whether in Source or Object
   form, that is based on (or derived from) the Work and for which the
   editorial revisions, annotations, elaborations, or other modifications
   represent, as a whole, an original work of authorship. For the purposes
   of this License, Derivative Works shall not include works that remain
   separable from, or merely link (or bind by name) to the interfaces of,
   the Work and Derivative Works thereof.

   "Contribution" shall mean any work of authorship, including
   the original version of the Work and any modifications or additions
   to that Work or Derivative Works thereof, that is intentionally
   submitted to Licensor for inclusion in the Work by the copyright owner
   or by an individual or Legal Entity authorized to submit on behalf of
   the copyright owner. For the purposes of this definition, "submitted"
   means any form of electronic, verbal, or written communication sent
   to the Licensor or its representatives, including but not limited to
   communication on electronic mailing lists, source code control systems,
   and issue tracking systems that are managed by, or on behalf of, the
   Licensor for the purpose of discussing and improving the Work, but
   excluding communication that is conspicuously marked or otherwise
   designated in writing by the copyright owner as "Not a Contribution."

   "Contributor" shall mean Licensor and any individual or Legal Entity
   on behalf of whom a Contribution has been received by Licensor and
   subsequently incorporated within the Work.

2. Grant of Copyright License. Subject to the terms and conditions of
   this License, each Contributor hereby grants to You a perpetual,
   worldwide, non-exclusive, no-charge, royalty-free, irrevocable
   copyright license to reproduce, prepare Derivative Works of,
   publicly display, publicly perform, sublicense, and distribute the
   Work and such Derivative Works in Source or Object form.

3. Grant of Patent License. Subject to the terms and conditions of
   this License, each Contributor hereby grants to You a perpetual,
   worldwide, non-exclusive, no-charge, royalty-free, irrevocable
   (except as stated in this section) patent license to make, have made,
   use, offer to sell, sell, import, and otherwise transfer the Work,
   where such license applies only to those patent claims licensable
   by such Contributor that are necessarily infringed by their
   Contribution(s) alone or by combination of their Contribution(s)
   with the Work to which such Contribution(s) was submitted. If You
   institute patent litigation against any entity (including a
   cross-claim or counterclaim in a lawsuit) alleging that the Work
   or a Contribution incorporated within the Work constitutes direct
   or contributory patent infringement, then any patent licenses
   granted to You under this License for that Work shall terminate
   as of the date such litigation is filed.

4. Redistribution. You may reproduce and distribute copies of the
   Work or Derivative Works thereof in any medium, with or without
   modifications, and in Source or Object form, provided that You
   meet the following conditions:

   (a) You must give any other recipients of the Work or
       Derivative Works a copy of this License; and

   (b) You must cause any modified files to carry prominent notices
       stating that You changed the files; and

   (c) You must retain, in the Source form of any Derivative Works
       that You distribute, all copyright, patent, trademark, and
       attribution notices from the Source form of the Work,
       excluding those notices that do not pertain to any part of
       the Derivative Works; and

   (d) If the Work includes a "NOTICE" text file as part of its
       distribution, then any Derivative Works that You distribute must
       include a readable copy of the attribution notices contained
       within such NOTICE file, excluding those notices that do not
       pertain to any part of the Derivative Works, in at least one
       of the following places: within a NOTICE text file distributed
       as part of the Derivative Works; within the Source form or
       documentation, if provided along with the Derivative Works; or,
       within a display generated by the Derivative Works, if and
       wherever such third-party notices normally appear. The contents
       of the NOTICE file are for informational purposes only and
       do not modify the License. You may add Your own attribution
       notices within Derivative Works that You distribute, alongside
       or as an addendum to the NOTICE text from the Work, provided
       that such additional attribution notices cannot be construed
       as modifying the License.

   You may add Your own copyright statement to Your modifications and
   may provide additional or different license terms and conditions
   for use, reproduction, or distribution of Your modifications, or
   for any such Derivative Works as a whole, provided Your use,
   reproduction, and distribution of the Work otherwise complies with
   the conditions stated in this License.

5. Submission of Contributions. Unless You explicitly state otherwise,
   any Contribution intentionally submitted for inclusion in the Work
   by You to the Licensor shall be under the terms and conditions of
   this License, without any additional terms or conditions.
   Notwithstanding the above, nothing herein shall supersede or modify
   the terms of any separate license agreement you may have executed
   with Licensor regarding such Contributions.

6. Trademarks. This License does not grant permission to use the trade
   names, trademarks, service marks, or product names of the Licensor,
   except as required for reasonable and customary use in describing the
   origin of the Work and reproducing the content of the NOTICE file.

7. Disclaimer of Warranty. Unless required by applicable law or
   agreed to in writing, Licensor provides the Work (and each
   Contributor provides its Contributions) on an "AS IS" BASIS,
   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or
   implied, including, without limitation, any warranties or conditions
   of TITLE, NON-INFRINGEMENT, MERCHANTABILITY, or FITNESS FOR A
   PARTICULAR PURPOSE. You are solely responsible for determining the
   appropriateness of using or redistributing the Work and assume any
   risks associated with Your exercise of permissions under this License.

8. Limitation of Liability. In no event and under no legal theory,
   whether in tort (including negligence), contract, or otherwise,
   unless required by applicable law (such as deliberate and grossly
   negligent acts) or agreed to in writing, shall any Contributor be
   liable to You for damages, including any direct, indirect, special,
   incidental, or consequential damages of any character arising as a
   result of this License or out of the use or inability to use the
   Work (including but not limited to damages for loss of goodwill,
   work stoppage, computer failure or malfunction, or any and all
   other commercial damages or losses), even if such Contributor
   has been advised of the possibility of such damages.

9. Accepting Warranty or Additional Liability. While redistributing
   the Work or Derivative Works thereof, You may choose to offer,
   and charge a fee for, acceptance of support, warranty, indemnity,
   or other liability obligations and/or rights consistent with this
   License. However, in accepting such obligations, You may act only
   on Your own behalf and on Your sole responsibility, not on behalf
   of any other Contributor, and only if You agree to indemnify,
   defend, and hold each Contributor harmless for any liability
   incurred by, or claims asserted against, such Contributor by reason
   of your accepting any such warranty or additional liability.

END OF TERMS AND CONDITIONS

APPENDIX: How to apply the Apache License to your work.

   To apply the Apache License to your work, attach the following
   boilerplate notice, with the fields enclosed by brackets "[]"
   replaced with your own identifying information. (Don't include
   the brackets!)  The text should be enclosed in the appropriate
   comment syntax for the file format. We also recommend that a
   file or class name and description of purpose be included on the
   same "printed page" as the copyright notice for easier
   identification within third-party archives.

Copyright [yyyy] [name of copyright owner]

Licensed under the Apache License, Version 2.0 (the "License");
you may not use this file except in compliance with the License.
You may obtain a copy of the License at

	http://www.apache.org/licenses/LICENSE-2.0

Unless required by applicable law or agreed to in writing, software
distributed under the License is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the License for the specific language governing permissions and
limitations under the License.
````

### Text 2: Apache License 2.0

Used by: ash 0.38.0+1.3.281

````text
Apache License

Version 2.0, January 2004

http://www.apache.org/licenses/

TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION

1. Definitions.

"License" shall mean the terms and conditions for use, reproduction, and distribution as defined by Sections 1 through 9 of this document.

"Licensor" shall mean the copyright owner or entity authorized by the copyright owner that is granting the License.

"Legal Entity" shall mean the union of the acting entity and all other entities that control, are controlled by, or are under common control with that entity. For the purposes of this definition, "control" means (i) the power, direct or indirect, to cause the direction or management of such entity, whether by contract or otherwise, or (ii) ownership of fifty percent (50%) or more of the outstanding shares, or (iii) beneficial ownership of such entity.

"You" (or "Your") shall mean an individual or Legal Entity exercising permissions granted by this License.

"Source" form shall mean the preferred form for making modifications, including but not limited to software source code, documentation source, and configuration files.

"Object" form shall mean any form resulting from mechanical transformation or translation of a Source form, including but not limited to compiled object code, generated documentation, and conversions to other media types.

"Work" shall mean the work of authorship, whether in Source or Object form, made available under the License, as indicated by a copyright notice that is included in or attached to the work (an example is provided in the Appendix below).

"Derivative Works" shall mean any work, whether in Source or Object form, that is based on (or derived from) the Work and for which the editorial revisions, annotations, elaborations, or other modifications represent, as a whole, an original work of authorship. For the purposes of this License, Derivative Works shall not include works that remain separable from, or merely link (or bind by name) to the interfaces of, the Work and Derivative Works thereof.

"Contribution" shall mean any work of authorship, including the original version of the Work and any modifications or additions to that Work or Derivative Works thereof, that is intentionally submitted to Licensor for inclusion in the Work by the copyright owner or by an individual or Legal Entity authorized to submit on behalf of the copyright owner. For the purposes of this definition, "submitted" means any form of electronic, verbal, or written communication sent to the Licensor or its representatives, including but not limited to communication on electronic mailing lists, source code control systems, and issue tracking systems that are managed by, or on behalf of, the Licensor for the purpose of discussing and improving the Work, but excluding communication that is conspicuously marked or otherwise designated in writing by the copyright owner as "Not a Contribution."

"Contributor" shall mean Licensor and any individual or Legal Entity on behalf of whom a Contribution has been received by Licensor and subsequently incorporated within the Work.

2. Grant of Copyright License. Subject to the terms and conditions of this License, each Contributor hereby grants to You a perpetual, worldwide, non-exclusive, no-charge, royalty-free, irrevocable copyright license to reproduce, prepare Derivative Works of, publicly display, publicly perform, sublicense, and distribute the Work and such Derivative Works in Source or Object form.

3. Grant of Patent License. Subject to the terms and conditions of this License, each Contributor hereby grants to You a perpetual, worldwide, non-exclusive, no-charge, royalty-free, irrevocable (except as stated in this section) patent license to make, have made, use, offer to sell, sell, import, and otherwise transfer the Work, where such license applies only to those patent claims licensable by such Contributor that are necessarily infringed by their Contribution(s) alone or by combination of their Contribution(s) with the Work to which such Contribution(s) was submitted. If You institute patent litigation against any entity (including a cross-claim or counterclaim in a lawsuit) alleging that the Work or a Contribution incorporated within the Work constitutes direct or contributory patent infringement, then any patent licenses granted to You under this License for that Work shall terminate as of the date such litigation is filed.

4. Redistribution. You may reproduce and distribute copies of the Work or Derivative Works thereof in any medium, with or without modifications, and in Source or Object form, provided that You meet the following conditions:

You must give any other recipients of the Work or Derivative Works a copy of this License; and
You must cause any modified files to carry prominent notices stating that You changed the files; and
You must retain, in the Source form of any Derivative Works that You distribute, all copyright, patent, trademark, and attribution notices from the Source form of the Work, excluding those notices that do not pertain to any part of the Derivative Works; and
If the Work includes a "NOTICE" text file as part of its distribution, then any Derivative Works that You distribute must include a readable copy of the attribution notices contained within such NOTICE file, excluding those notices that do not pertain to any part of the Derivative Works, in at least one of the following places: within a NOTICE text file distributed as part of the Derivative Works; within the Source form or documentation, if provided along with the Derivative Works; or, within a display generated by the Derivative Works, if and wherever such third-party notices normally appear. The contents of the NOTICE file are for informational purposes only and do not modify the License. You may add Your own attribution notices within Derivative Works that You distribute, alongside or as an addendum to the NOTICE text from the Work, provided that such additional attribution notices cannot be construed as modifying the License.

You may add Your own copyright statement to Your modifications and may provide additional or different license terms and conditions for use, reproduction, or distribution of Your modifications, or for any such Derivative Works as a whole, provided Your use, reproduction, and distribution of the Work otherwise complies with the conditions stated in this License.
5. Submission of Contributions. Unless You explicitly state otherwise, any Contribution intentionally submitted for inclusion in the Work by You to the Licensor shall be under the terms and conditions of this License, without any additional terms or conditions. Notwithstanding the above, nothing herein shall supersede or modify the terms of any separate license agreement you may have executed with Licensor regarding such Contributions.

6. Trademarks. This License does not grant permission to use the trade names, trademarks, service marks, or product names of the Licensor, except as required for reasonable and customary use in describing the origin of the Work and reproducing the content of the NOTICE file.

7. Disclaimer of Warranty. Unless required by applicable law or agreed to in writing, Licensor provides the Work (and each Contributor provides its Contributions) on an "AS IS" BASIS, WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied, including, without limitation, any warranties or conditions of TITLE, NON-INFRINGEMENT, MERCHANTABILITY, or FITNESS FOR A PARTICULAR PURPOSE. You are solely responsible for determining the appropriateness of using or redistributing the Work and assume any risks associated with Your exercise of permissions under this License.

8. Limitation of Liability. In no event and under no legal theory, whether in tort (including negligence), contract, or otherwise, unless required by applicable law (such as deliberate and grossly negligent acts) or agreed to in writing, shall any Contributor be liable to You for damages, including any direct, indirect, special, incidental, or consequential damages of any character arising as a result of this License or out of the use or inability to use the Work (including but not limited to damages for loss of goodwill, work stoppage, computer failure or malfunction, or any and all other commercial damages or losses), even if such Contributor has been advised of the possibility of such damages.

9. Accepting Warranty or Additional Liability. While redistributing the Work or Derivative Works thereof, You may choose to offer, and charge a fee for, acceptance of support, warranty, indemnity, or other liability obligations and/or rights consistent with this License. However, in accepting such obligations, You may act only on Your own behalf and on Your sole responsibility, not on behalf of any other Contributor, and only if You agree to indemnify, defend, and hold each Contributor harmless for any liability incurred by, or claims asserted against, such Contributor by reason of your accepting any such warranty or additional liability.

END OF TERMS AND CONDITIONS

Copyright 2016 Maik Klein

Licensed under the Apache License, Version 2.0 (the "License");
you may not use this file except in compliance with the License.
You may obtain a copy of the License at

    http://www.apache.org/licenses/LICENSE-2.0

Unless required by applicable law or agreed to in writing, software
distributed under the License is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the License for the specific language governing permissions and
limitations under the License.
````

### Text 3: Apache License 2.0

Used by: dirs 6.0.0, dirs-sys 0.5.0

````text
                              Apache License
                        Version 2.0, January 2004
                     http://www.apache.org/licenses/

TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION

1. Definitions.

   "License" shall mean the terms and conditions for use, reproduction,
   and distribution as defined by Sections 1 through 9 of this document.

   "Licensor" shall mean the copyright owner or entity authorized by
   the copyright owner that is granting the License.

   "Legal Entity" shall mean the union of the acting entity and all
   other entities that control, are controlled by, or are under common
   control with that entity. For the purposes of this definition,
   "control" means (i) the power, direct or indirect, to cause the
   direction or management of such entity, whether by contract or
   otherwise, or (ii) ownership of fifty percent (50%) or more of the
   outstanding shares, or (iii) beneficial ownership of such entity.

   "You" (or "Your") shall mean an individual or Legal Entity
   exercising permissions granted by this License.

   "Source" form shall mean the preferred form for making modifications,
   including but not limited to software source code, documentation
   source, and configuration files.

   "Object" form shall mean any form resulting from mechanical
   transformation or translation of a Source form, including but
   not limited to compiled object code, generated documentation,
   and conversions to other media types.

   "Work" shall mean the work of authorship, whether in Source or
   Object form, made available under the License, as indicated by a
   copyright notice that is included in or attached to the work
   (an example is provided in the Appendix below).

   "Derivative Works" shall mean any work, whether in Source or Object
   form, that is based on (or derived from) the Work and for which the
   editorial revisions, annotations, elaborations, or other modifications
   represent, as a whole, an original work of authorship. For the purposes
   of this License, Derivative Works shall not include works that remain
   separable from, or merely link (or bind by name) to the interfaces of,
   the Work and Derivative Works thereof.

   "Contribution" shall mean any work of authorship, including
   the original version of the Work and any modifications or additions
   to that Work or Derivative Works thereof, that is intentionally
   submitted to Licensor for inclusion in the Work by the copyright owner
   or by an individual or Legal Entity authorized to submit on behalf of
   the copyright owner. For the purposes of this definition, "submitted"
   means any form of electronic, verbal, or written communication sent
   to the Licensor or its representatives, including but not limited to
   communication on electronic mailing lists, source code control systems,
   and issue tracking systems that are managed by, or on behalf of, the
   Licensor for the purpose of discussing and improving the Work, but
   excluding communication that is conspicuously marked or otherwise
   designated in writing by the copyright owner as "Not a Contribution."

   "Contributor" shall mean Licensor and any individual or Legal Entity
   on behalf of whom a Contribution has been received by Licensor and
   subsequently incorporated within the Work.

2. Grant of Copyright License. Subject to the terms and conditions of
   this License, each Contributor hereby grants to You a perpetual,
   worldwide, non-exclusive, no-charge, royalty-free, irrevocable
   copyright license to reproduce, prepare Derivative Works of,
   publicly display, publicly perform, sublicense, and distribute the
   Work and such Derivative Works in Source or Object form.

3. Grant of Patent License. Subject to the terms and conditions of
   this License, each Contributor hereby grants to You a perpetual,
   worldwide, non-exclusive, no-charge, royalty-free, irrevocable
   (except as stated in this section) patent license to make, have made,
   use, offer to sell, sell, import, and otherwise transfer the Work,
   where such license applies only to those patent claims licensable
   by such Contributor that are necessarily infringed by their
   Contribution(s) alone or by combination of their Contribution(s)
   with the Work to which such Contribution(s) was submitted. If You
   institute patent litigation against any entity (including a
   cross-claim or counterclaim in a lawsuit) alleging that the Work
   or a Contribution incorporated within the Work constitutes direct
   or contributory patent infringement, then any patent licenses
   granted to You under this License for that Work shall terminate
   as of the date such litigation is filed.

4. Redistribution. You may reproduce and distribute copies of the
   Work or Derivative Works thereof in any medium, with or without
   modifications, and in Source or Object form, provided that You
   meet the following conditions:

   (a) You must give any other recipients of the Work or
       Derivative Works a copy of this License; and

   (b) You must cause any modified files to carry prominent notices
       stating that You changed the files; and

   (c) You must retain, in the Source form of any Derivative Works
       that You distribute, all copyright, patent, trademark, and
       attribution notices from the Source form of the Work,
       excluding those notices that do not pertain to any part of
       the Derivative Works; and

   (d) If the Work includes a "NOTICE" text file as part of its
       distribution, then any Derivative Works that You distribute must
       include a readable copy of the attribution notices contained
       within such NOTICE file, excluding those notices that do not
       pertain to any part of the Derivative Works, in at least one
       of the following places: within a NOTICE text file distributed
       as part of the Derivative Works; within the Source form or
       documentation, if provided along with the Derivative Works; or,
       within a display generated by the Derivative Works, if and
       wherever such third-party notices normally appear. The contents
       of the NOTICE file are for informational purposes only and
       do not modify the License. You may add Your own attribution
       notices within Derivative Works that You distribute, alongside
       or as an addendum to the NOTICE text from the Work, provided
       that such additional attribution notices cannot be construed
       as modifying the License.

   You may add Your own copyright statement to Your modifications and
   may provide additional or different license terms and conditions
   for use, reproduction, or distribution of Your modifications, or
   for any such Derivative Works as a whole, provided Your use,
   reproduction, and distribution of the Work otherwise complies with
   the conditions stated in this License.

5. Submission of Contributions. Unless You explicitly state otherwise,
   any Contribution intentionally submitted for inclusion in the Work
   by You to the Licensor shall be under the terms and conditions of
   this License, without any additional terms or conditions.
   Notwithstanding the above, nothing herein shall supersede or modify
   the terms of any separate license agreement you may have executed
   with Licensor regarding such Contributions.

6. Trademarks. This License does not grant permission to use the trade
   names, trademarks, service marks, or product names of the Licensor,
   except as required for reasonable and customary use in describing the
   origin of the Work and reproducing the content of the NOTICE file.

7. Disclaimer of Warranty. Unless required by applicable law or
   agreed to in writing, Licensor provides the Work (and each
   Contributor provides its Contributions) on an "AS IS" BASIS,
   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or
   implied, including, without limitation, any warranties or conditions
   of TITLE, NON-INFRINGEMENT, MERCHANTABILITY, or FITNESS FOR A
   PARTICULAR PURPOSE. You are solely responsible for determining the
   appropriateness of using or redistributing the Work and assume any
   risks associated with Your exercise of permissions under this License.

8. Limitation of Liability. In no event and under no legal theory,
   whether in tort (including negligence), contract, or otherwise,
   unless required by applicable law (such as deliberate and grossly
   negligent acts) or agreed to in writing, shall any Contributor be
   liable to You for damages, including any direct, indirect, special,
   incidental, or consequential damages of any character arising as a
   result of this License or out of the use or inability to use the
   Work (including but not limited to damages for loss of goodwill,
   work stoppage, computer failure or malfunction, or any and all
   other commercial damages or losses), even if such Contributor
   has been advised of the possibility of such damages.

9. Accepting Warranty or Additional Liability. While redistributing
   the Work or Derivative Works thereof, You may choose to offer,
   and charge a fee for, acceptance of support, warranty, indemnity,
   or other liability obligations and/or rights consistent with this
   License. However, in accepting such obligations, You may act only
   on Your own behalf and on Your sole responsibility, not on behalf
   of any other Contributor, and only if You agree to indemnify,
   defend, and hold each Contributor harmless for any liability
   incurred by, or claims asserted against, such Contributor by reason
   of your accepting any such warranty or additional liability.
````

### Text 4: Apache License 2.0

Used by: nsh-base 0.6.1, nsh-core 0.6.1, nsh-engine 0.6.1, nsh-linux-app 0.6.1, nsh-macos-app 0.6.1, nsh-platform-apple 0.6.1, nsh-platform-linux 0.6.1, nsh-platform-macos 0.6.1, nsh-platform-web 0.6.1, nsh-platform-windows 0.6.1, nsh-updater 0.6.1, nsh-windows-app 0.6.1

````text
Licensed under the Apache License, Version 2.0 (the "License");
you may not use this file except in compliance with the License.
You may obtain a copy of the License at

	http://www.apache.org/licenses/LICENSE-2.0

Unless required by applicable law or agreed to in writing, software
distributed under the License is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the License for the specific language governing permissions and
limitations under the License.

                              Apache License
                        Version 2.0, January 2004
                     http://www.apache.org/licenses/

TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION

1. Definitions.

   "License" shall mean the terms and conditions for use, reproduction,
   and distribution as defined by Sections 1 through 9 of this document.

   "Licensor" shall mean the copyright owner or entity authorized by
   the copyright owner that is granting the License.

   "Legal Entity" shall mean the union of the acting entity and all
   other entities that control, are controlled by, or are under common
   control with that entity. For the purposes of this definition,
   "control" means (i) the power, direct or indirect, to cause the
   direction or management of such entity, whether by contract or
   otherwise, or (ii) ownership of fifty percent (50%) or more of the
   outstanding shares, or (iii) beneficial ownership of such entity.

   "You" (or "Your") shall mean an individual or Legal Entity
   exercising permissions granted by this License.

   "Source" form shall mean the preferred form for making modifications,
   including but not limited to software source code, documentation
   source, and configuration files.

   "Object" form shall mean any form resulting from mechanical
   transformation or translation of a Source form, including but
   not limited to compiled object code, generated documentation,
   and conversions to other media types.

   "Work" shall mean the work of authorship, whether in Source or
   Object form, made available under the License, as indicated by a
   copyright notice that is included in or attached to the work
   (an example is provided in the Appendix below).

   "Derivative Works" shall mean any work, whether in Source or Object
   form, that is based on (or derived from) the Work and for which the
   editorial revisions, annotations, elaborations, or other modifications
   represent, as a whole, an original work of authorship. For the purposes
   of this License, Derivative Works shall not include works that remain
   separable from, or merely link (or bind by name) to the interfaces of,
   the Work and Derivative Works thereof.

   "Contribution" shall mean any work of authorship, including
   the original version of the Work and any modifications or additions
   to that Work or Derivative Works thereof, that is intentionally
   submitted to Licensor for inclusion in the Work by the copyright owner
   or by an individual or Legal Entity authorized to submit on behalf of
   the copyright owner. For the purposes of this definition, "submitted"
   means any form of electronic, verbal, or written communication sent
   to the Licensor or its representatives, including but not limited to
   communication on electronic mailing lists, source code control systems,
   and issue tracking systems that are managed by, or on behalf of, the
   Licensor for the purpose of discussing and improving the Work, but
   excluding communication that is conspicuously marked or otherwise
   designated in writing by the copyright owner as "Not a Contribution."

   "Contributor" shall mean Licensor and any individual or Legal Entity
   on behalf of whom a Contribution has been received by Licensor and
   subsequently incorporated within the Work.

2. Grant of Copyright License. Subject to the terms and conditions of
   this License, each Contributor hereby grants to You a perpetual,
   worldwide, non-exclusive, no-charge, royalty-free, irrevocable
   copyright license to reproduce, prepare Derivative Works of,
   publicly display, publicly perform, sublicense, and distribute the
   Work and such Derivative Works in Source or Object form.

3. Grant of Patent License. Subject to the terms and conditions of
   this License, each Contributor hereby grants to You a perpetual,
   worldwide, non-exclusive, no-charge, royalty-free, irrevocable
   (except as stated in this section) patent license to make, have made,
   use, offer to sell, sell, import, and otherwise transfer the Work,
   where such license applies only to those patent claims licensable
   by such Contributor that are necessarily infringed by their
   Contribution(s) alone or by combination of their Contribution(s)
   with the Work to which such Contribution(s) was submitted. If You
   institute patent litigation against any entity (including a
   cross-claim or counterclaim in a lawsuit) alleging that the Work
   or a Contribution incorporated within the Work constitutes direct
   or contributory patent infringement, then any patent licenses
   granted to You under this License for that Work shall terminate
   as of the date such litigation is filed.

4. Redistribution. You may reproduce and distribute copies of the
   Work or Derivative Works thereof in any medium, with or without
   modifications, and in Source or Object form, provided that You
   meet the following conditions:

   (a) You must give any other recipients of the Work or
       Derivative Works a copy of this License; and

   (b) You must cause any modified files to carry prominent notices
       stating that You changed the files; and

   (c) You must retain, in the Source form of any Derivative Works
       that You distribute, all copyright, patent, trademark, and
       attribution notices from the Source form of the Work,
       excluding those notices that do not pertain to any part of
       the Derivative Works; and

   (d) If the Work includes a "NOTICE" text file as part of its
       distribution, then any Derivative Works that You distribute must
       include a readable copy of the attribution notices contained
       within such NOTICE file, excluding those notices that do not
       pertain to any part of the Derivative Works, in at least one
       of the following places: within a NOTICE text file distributed
       as part of the Derivative Works; within the Source form or
       documentation, if provided along with the Derivative Works; or,
       within a display generated by the Derivative Works, if and
       wherever such third-party notices normally appear. The contents
       of the NOTICE file are for informational purposes only and
       do not modify the License. You may add Your own attribution
       notices within Derivative Works that You distribute, alongside
       or as an addendum to the NOTICE text from the Work, provided
       that such additional attribution notices cannot be construed
       as modifying the License.

   You may add Your own copyright statement to Your modifications and
   may provide additional or different license terms and conditions
   for use, reproduction, or distribution of Your modifications, or
   for any such Derivative Works as a whole, provided Your use,
   reproduction, and distribution of the Work otherwise complies with
   the conditions stated in this License.

5. Submission of Contributions. Unless You explicitly state otherwise,
   any Contribution intentionally submitted for inclusion in the Work
   by You to the Licensor shall be under the terms and conditions of
   this License, without any additional terms or conditions.
   Notwithstanding the above, nothing herein shall supersede or modify
   the terms of any separate license agreement you may have executed
   with Licensor regarding such Contributions.

6. Trademarks. This License does not grant permission to use the trade
   names, trademarks, service marks, or product names of the Licensor,
   except as required for reasonable and customary use in describing the
   origin of the Work and reproducing the content of the NOTICE file.

7. Disclaimer of Warranty. Unless required by applicable law or
   agreed to in writing, Licensor provides the Work (and each
   Contributor provides its Contributions) on an "AS IS" BASIS,
   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or
   implied, including, without limitation, any warranties or conditions
   of TITLE, NON-INFRINGEMENT, MERCHANTABILITY, or FITNESS FOR A
   PARTICULAR PURPOSE. You are solely responsible for determining the
   appropriateness of using or redistributing the Work and assume any
   risks associated with Your exercise of permissions under this License.

8. Limitation of Liability. In no event and under no legal theory,
   whether in tort (including negligence), contract, or otherwise,
   unless required by applicable law (such as deliberate and grossly
   negligent acts) or agreed to in writing, shall any Contributor be
   liable to You for damages, including any direct, indirect, special,
   incidental, or consequential damages of any character arising as a
   result of this License or out of the use or inability to use the
   Work (including but not limited to damages for loss of goodwill,
   work stoppage, computer failure or malfunction, or any and all
   other commercial damages or losses), even if such Contributor
   has been advised of the possibility of such damages.

9. Accepting Warranty or Additional Liability. While redistributing
   the Work or Derivative Works thereof, You may choose to offer,
   and charge a fee for, acceptance of support, warranty, indemnity,
   or other liability obligations and/or rights consistent with this
   License. However, in accepting such obligations, You may act only
   on Your own behalf and on Your sole responsibility, not on behalf
   of any other Contributor, and only if You agree to indemnify,
   defend, and hold each Contributor harmless for any liability
   incurred by, or claims asserted against, such Contributor by reason
   of your accepting any such warranty or additional liability.

END OF TERMS AND CONDITIONS
````

### Text 5: BSD 2-Clause License

Used by: arrayref 0.3.9

````text
Copyright (c) 2015 David Roundy <roundyd@physics.oregonstate.edu>
All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are
met:

1. Redistributions of source code must retain the above copyright
   notice, this list of conditions and the following disclaimer.

2. Redistributions in binary form must reproduce the above copyright
   notice, this list of conditions and the following disclaimer in the
   documentation and/or other materials provided with the
   distribution.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
"AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
HOLDER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
````

### Text 6: BSD 2-Clause License

Used by: onig\_sys 69.9.3

````text
Oniguruma LICENSE
-----------------

Copyright (c) 2002-2021  K.Kosako  <kkosako0@gmail.com>
All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions
are met:
1. Redistributions of source code must retain the above copyright
   notice, this list of conditions and the following disclaimer.
2. Redistributions in binary form must reproduce the above copyright
   notice, this list of conditions and the following disclaimer in the
   documentation and/or other materials provided with the distribution.

THIS SOFTWARE IS PROVIDED BY THE AUTHOR AND CONTRIBUTORS ``AS IS'' AND
ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE
ARE DISCLAIMED.  IN NO EVENT SHALL THE AUTHOR OR CONTRIBUTORS BE LIABLE
FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL
DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS
OR SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION)
HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT
LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY
OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF
SUCH DAMAGE.
````

### Text 7: BSD 2-Clause License

Used by: squashfuse 0.5.2 (in the AppImage runtime)

````text
The squashfuse distribution as a whole is copyright Dave
Vasilevsky and is subject to the copyright notice reproduced at
the bottom of this file.

The file squashfs_fs.h is copyright Phillip Lougher and, with his permission,
subject to the same license.


Copyright (c) 2012 Dave Vasilevsky <dave@vasilevsky.ca>
                   Phillip Lougher <phillip@squashfs.org.uk>
All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions
are met:
1. Redistributions of source code must retain the above copyright
   notice, this list of conditions and the following disclaimer.
2. Redistributions in binary form must reproduce the above copyright
   notice, this list of conditions and the following disclaimer in the
   documentation and/or other materials provided with the distribution.

THIS SOFTWARE IS PROVIDED BY THE AUTHOR(S) ``AS IS'' AND ANY EXPRESS OR
IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED WARRANTIES
OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE DISCLAIMED.
IN NO EVENT SHALL THE AUTHOR(S) BE LIABLE FOR ANY DIRECT, INDIRECT,
INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT
NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF
THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
````

### Text 8: BSD 2-Clause License

Used by: two-face 0.4.5

````text
Copyright (c) 2012, Colin T.A. Gray
All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are met:

1. Redistributions of source code must retain the above copyright notice, this
   list of conditions and the following disclaimer.
2. Redistributions in binary form must reproduce the above copyright notice,
   this list of conditions and the following disclaimer in the documentation
   and/or other materials provided with the distribution.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS" AND
ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED
WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT OWNER OR CONTRIBUTORS BE LIABLE FOR
ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES
(INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES;
LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND
ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS
SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.

The views and conclusions contained in the software and documentation are those
of the authors and should not be interpreted as representing official policies,
either expressed or implied, of this project.
````

### Text 9: BSD 2-Clause License

Used by: two-face 0.4.5

````text
Copyright (c) 2014, Andrew Fricke
All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are met:

* Redistributions of source code must retain the above copyright notice, this
  list of conditions and the following disclaimer.

* Redistributions in binary form must reproduce the above copyright notice,
  this list of conditions and the following disclaimer in the documentation
  and/or other materials provided with the distribution.

* The names of its contributors may not be used to endorse or promote products
  derived from this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS" AND
ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED
WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE
FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL
DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR
SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER
CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY,
OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
````

### Text 10: BSD 2-Clause License

Used by: two-face 0.4.5

````text
Copyright (c) 2014, Jez Cope
All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are met:

* Redistributions of source code must retain the above copyright notice, this
  list of conditions and the following disclaimer.

* Redistributions in binary form must reproduce the above copyright notice,
  this list of conditions and the following disclaimer in the documentation
  and/or other materials provided with the distribution.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS"
AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE
FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL
DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR
SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER
CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY,
OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
````

### Text 11: BSD 2-Clause License

Used by: zerocopy 0.8.63

````text
Copyright 2019 The Fuchsia Authors.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are
met:

   * Redistributions of source code must retain the above copyright
notice, this list of conditions and the following disclaimer.
   * Redistributions in binary form must reproduce the above
copyright notice, this list of conditions and the following disclaimer
in the documentation and/or other materials provided with the
distribution.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
"AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
````

### Text 12: BSD 2-Clause License

Used by: zstd-sys 2.1.3+zstd.1.5.7

````text
The decoders for legacy formats, in zstd/lib/legacy/, include code under the
2-clause BSD license:

BSD 2-Clause License

Copyright (C) 2013-2016, Yann Collet.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are
met:

    * Redistributions of source code must retain the above copyright
notice, this list of conditions and the following disclaimer.
    * Redistributions in binary form must reproduce the above
copyright notice, this list of conditions and the following disclaimer
in the documentation and/or other materials provided with the
distribution.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
"AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
````

### Text 13: BSD 3-Clause License

Used by: alloc-no-stdlib 2.0.4, alloc-no-stdlib 3.0.0, alloc-stdlib 0.2.4, brotli 7.0.0, brotli-decompressor 4.0.3, brotli-decompressor 6.3.2

````text
All rights reserved.

Redistribution and use in source and binary forms, with or without modification, are permitted provided that the following conditions are met:

1. Redistributions of source code must retain the above copyright notice, this list of conditions and the following disclaimer.

2. Redistributions in binary form must reproduce the above copyright notice, this list of conditions and the following disclaimer in the documentation and/or other materials provided with the distribution.

3. Neither the name of the copyright holder nor the names of its contributors may be used to endorse or promote products derived from this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
````

### Text 14: BSD 3-Clause License

Used by: curve25519-dalek 4.1.3

````text
Copyright (c) 2016-2021 isis agora lovecruft. All rights reserved.
Copyright (c) 2016-2021 Henry de Valence. All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are
met:

1. Redistributions of source code must retain the above copyright
notice, this list of conditions and the following disclaimer.

2. Redistributions in binary form must reproduce the above copyright
notice, this list of conditions and the following disclaimer in the
documentation and/or other materials provided with the distribution.

3. Neither the name of the copyright holder nor the names of its
contributors may be used to endorse or promote products derived from
this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS
IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED
TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A
PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
HOLDER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED
TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR
PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF
LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING
NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS
SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.

========================================================================

Portions of curve25519-dalek were originally derived from Adam Langley's
Go ed25519 implementation, found at <https://github.com/agl/ed25519/>,
under the following licence:

========================================================================

Copyright (c) 2012 The Go Authors. All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are
met:

   * Redistributions of source code must retain the above copyright
notice, this list of conditions and the following disclaimer.
   * Redistributions in binary form must reproduce the above
copyright notice, this list of conditions and the following disclaimer
in the documentation and/or other materials provided with the
distribution.
   * Neither the name of Google Inc. nor the names of its
contributors may be used to endorse or promote products derived from
this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS
IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED
TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A
PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT OWNER
OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL,
EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO,
PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR
PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF
LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING
NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS
SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
````

### Text 15: BSD 3-Clause License

Used by: ed25519-dalek 2.2.0, encoding\_rs 0.8.44, moxcms 0.8.1, pxfm 0.1.30, subtle 2.6.1

````text
Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are
met:

1. Redistributions of source code must retain the above copyright
notice, this list of conditions and the following disclaimer.

2. Redistributions in binary form must reproduce the above copyright
notice, this list of conditions and the following disclaimer in the
documentation and/or other materials provided with the distribution.

3. Neither the name of the copyright holder nor the names of its
contributors may be used to endorse or promote products derived from
this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS
IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED
TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A
PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
HOLDER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED
TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR
PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF
LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING
NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS
SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
````

### Text 16: BSD 3-Clause License

Used by: matchit 0.8.4

````text
BSD 3-Clause License

Copyright (c) 2013, Julien Schmidt
All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are met:

1. Redistributions of source code must retain the above copyright notice, this
   list of conditions and the following disclaimer.

2. Redistributions in binary form must reproduce the above copyright notice,
   this list of conditions and the following disclaimer in the documentation
   and/or other materials provided with the distribution.

3. Neither the name of the copyright holder nor the names of its
   contributors may be used to endorse or promote products derived from
   this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS"
AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE
FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL
DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR
SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER
CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY,
OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
````

### Text 17: BSD 3-Clause License

Used by: snap 1.1.2, tiny-skia 0.11.4, tiny-skia-path 0.11.4

````text
Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are
met:

    * Redistributions of source code must retain the above copyright
notice, this list of conditions and the following disclaimer.
    * Redistributions in binary form must reproduce the above
copyright notice, this list of conditions and the following disclaimer
in the documentation and/or other materials provided with the
distribution.
    * Neither the name of the copyright holder nor the names of its
contributors may be used to endorse or promote products derived from
this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
"AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
````

### Text 18: BSD 3-Clause License

Used by: V8 (JSON error messages, rewritten in JavaScript)

````text
Copyright 2014, the V8 project authors. All rights reserved.
Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are
met:

    * Redistributions of source code must retain the above copyright
      notice, this list of conditions and the following disclaimer.
    * Redistributions in binary form must reproduce the above
      copyright notice, this list of conditions and the following
      disclaimer in the documentation and/or other materials provided
      with the distribution.
    * Neither the name of Google Inc. nor the names of its
      contributors may be used to endorse or promote products derived
      from this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
"AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
````

### Text 19: BSD 3-Clause License

Used by: zstd 0.13.5, zstd 0.14.4, zstd-safe 7.4.1, zstd-safe 8.3.0, zstd-sys 2.1.3+zstd.1.5.7

````text
BSD 3-Clause License

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are met:

1. Redistributions of source code must retain the above copyright notice, this
   list of conditions and the following disclaimer.

2. Redistributions in binary form must reproduce the above copyright notice,
   this list of conditions and the following disclaimer in the documentation
   and/or other materials provided with the distribution.

3. Neither the name of the copyright holder nor the names of its
   contributors may be used to endorse or promote products derived from
   this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS"
AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE
FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL
DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR
SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER
CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY,
OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
````

### Text 20: BSD 3-Clause License

Used by: zstd-sys 2.1.3+zstd.1.5.7

````text
The auto-generated bindings are under the 3-clause BSD license:

BSD License

For Zstandard software

Copyright (c) Meta Platforms, Inc. and affiliates. All rights reserved.

Redistribution and use in source and binary forms, with or without modification,
are permitted provided that the following conditions are met:

 * Redistributions of source code must retain the above copyright notice, this
   list of conditions and the following disclaimer.

 * Redistributions in binary form must reproduce the above copyright notice,
   this list of conditions and the following disclaimer in the documentation
   and/or other materials provided with the distribution.

 * Neither the name Facebook, nor Meta, nor the names of its contributors may
   be used to endorse or promote products derived from this software without
   specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS" AND
ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED
WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE FOR
ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES
(INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES;
LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON
ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS
SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
````

### Text 21: BSD 3-Clause License

Used by: zstd-sys 2.1.3+zstd.1.5.7, zstd 1.5.6 (in the AppImage runtime)

````text
BSD License

For Zstandard software

Redistribution and use in source and binary forms, with or without modification,
are permitted provided that the following conditions are met:

 * Redistributions of source code must retain the above copyright notice, this
   list of conditions and the following disclaimer.

 * Redistributions in binary form must reproduce the above copyright notice,
   this list of conditions and the following disclaimer in the documentation
   and/or other materials provided with the distribution.

 * Neither the name Facebook, nor Meta, nor the names of its contributors may
   be used to endorse or promote products derived from this software without
   specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS" AND
ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED
WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE FOR
ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES
(INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES;
LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON
ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS
SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
````

### Text 22: BSD Zero Clause License

Used by: adler2 2.0.1

````text
Copyright (C) Jonas Schievink <jonasschievink@gmail.com>

Permission to use, copy, modify, and/or distribute this software for
any purpose with or without fee is hereby granted.

THE SOFTWARE IS PROVIDED "AS IS" AND THE AUTHOR DISCLAIMS ALL WARRANTIES
WITH REGARD TO THIS SOFTWARE INCLUDING ALL IMPLIED WARRANTIES OF
MERCHANTABILITY AND FITNESS. IN NO EVENT SHALL THE AUTHOR BE LIABLE FOR
ANY SPECIAL, DIRECT, INDIRECT, OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES
WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS, WHETHER IN
AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION, ARISING OUT
OF OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THIS SOFTWARE.
````

### Text 23: Boost Software License 1.0

Used by: ryu 1.0.23

````text
Boost Software License - Version 1.0 - August 17th, 2003

Permission is hereby granted, free of charge, to any person or organization
obtaining a copy of the software and accompanying documentation covered by
this license (the "Software") to use, reproduce, display, distribute,
execute, and transmit the Software, and to prepare derivative works of the
Software, and to permit third-parties to whom the Software is furnished to
do so, all subject to the following:

The copyright notices in the Software and this entire statement, including
the above license grant, this restriction and the following disclaimer,
must be included in all copies of the Software, in whole or in part, and
all derivative works of the Software, unless such copies or derivative
works are solely in the form of machine-executable object code generated by
a source language processor.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE, TITLE AND NON-INFRINGEMENT. IN NO EVENT
SHALL THE COPYRIGHT HOLDERS OR ANYONE DISTRIBUTING THE SOFTWARE BE LIABLE
FOR ANY DAMAGES OR OTHER LIABILITY, WHETHER IN CONTRACT, TORT OR OTHERWISE,
ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
DEALINGS IN THE SOFTWARE.
````

### Text 24: CC0 1.0 Universal

Used by: constant\_time\_eq 0.6.1, hexf-parse 0.2.1

````text
Creative Commons Legal Code

CC0 1.0 Universal

    CREATIVE COMMONS CORPORATION IS NOT A LAW FIRM AND DOES NOT PROVIDE
    LEGAL SERVICES. DISTRIBUTION OF THIS DOCUMENT DOES NOT CREATE AN
    ATTORNEY-CLIENT RELATIONSHIP. CREATIVE COMMONS PROVIDES THIS
    INFORMATION ON AN "AS-IS" BASIS. CREATIVE COMMONS MAKES NO WARRANTIES
    REGARDING THE USE OF THIS DOCUMENT OR THE INFORMATION OR WORKS
    PROVIDED HEREUNDER, AND DISCLAIMS LIABILITY FOR DAMAGES RESULTING FROM
    THE USE OF THIS DOCUMENT OR THE INFORMATION OR WORKS PROVIDED
    HEREUNDER.

Statement of Purpose

The laws of most jurisdictions throughout the world automatically confer
exclusive Copyright and Related Rights (defined below) upon the creator
and subsequent owner(s) (each and all, an "owner") of an original work of
authorship and/or a database (each, a "Work").

Certain owners wish to permanently relinquish those rights to a Work for
the purpose of contributing to a commons of creative, cultural and
scientific works ("Commons") that the public can reliably and without fear
of later claims of infringement build upon, modify, incorporate in other
works, reuse and redistribute as freely as possible in any form whatsoever
and for any purposes, including without limitation commercial purposes.
These owners may contribute to the Commons to promote the ideal of a free
culture and the further production of creative, cultural and scientific
works, or to gain reputation or greater distribution for their Work in
part through the use and efforts of others.

For these and/or other purposes and motivations, and without any
expectation of additional consideration or compensation, the person
associating CC0 with a Work (the "Affirmer"), to the extent that he or she
is an owner of Copyright and Related Rights in the Work, voluntarily
elects to apply CC0 to the Work and publicly distribute the Work under its
terms, with knowledge of his or her Copyright and Related Rights in the
Work and the meaning and intended legal effect of CC0 on those rights.

1. Copyright and Related Rights. A Work made available under CC0 may be
protected by copyright and related or neighboring rights ("Copyright and
Related Rights"). Copyright and Related Rights include, but are not
limited to, the following:

  i. the right to reproduce, adapt, distribute, perform, display,
     communicate, and translate a Work;
 ii. moral rights retained by the original author(s) and/or performer(s);
iii. publicity and privacy rights pertaining to a person's image or
     likeness depicted in a Work;
 iv. rights protecting against unfair competition in regards to a Work,
     subject to the limitations in paragraph 4(a), below;
  v. rights protecting the extraction, dissemination, use and reuse of data
     in a Work;
 vi. database rights (such as those arising under Directive 96/9/EC of the
     European Parliament and of the Council of 11 March 1996 on the legal
     protection of databases, and under any national implementation
     thereof, including any amended or successor version of such
     directive); and
vii. other similar, equivalent or corresponding rights throughout the
     world based on applicable law or treaty, and any national
     implementations thereof.

2. Waiver. To the greatest extent permitted by, but not in contravention
of, applicable law, Affirmer hereby overtly, fully, permanently,
irrevocably and unconditionally waives, abandons, and surrenders all of
Affirmer's Copyright and Related Rights and associated claims and causes
of action, whether now known or unknown (including existing as well as
future claims and causes of action), in the Work (i) in all territories
worldwide, (ii) for the maximum duration provided by applicable law or
treaty (including future time extensions), (iii) in any current or future
medium and for any number of copies, and (iv) for any purpose whatsoever,
including without limitation commercial, advertising or promotional
purposes (the "Waiver"). Affirmer makes the Waiver for the benefit of each
member of the public at large and to the detriment of Affirmer's heirs and
successors, fully intending that such Waiver shall not be subject to
revocation, rescission, cancellation, termination, or any other legal or
equitable action to disrupt the quiet enjoyment of the Work by the public
as contemplated by Affirmer's express Statement of Purpose.

3. Public License Fallback. Should any part of the Waiver for any reason
be judged legally invalid or ineffective under applicable law, then the
Waiver shall be preserved to the maximum extent permitted taking into
account Affirmer's express Statement of Purpose. In addition, to the
extent the Waiver is so judged Affirmer hereby grants to each affected
person a royalty-free, non transferable, non sublicensable, non exclusive,
irrevocable and unconditional license to exercise Affirmer's Copyright and
Related Rights in the Work (i) in all territories worldwide, (ii) for the
maximum duration provided by applicable law or treaty (including future
time extensions), (iii) in any current or future medium and for any number
of copies, and (iv) for any purpose whatsoever, including without
limitation commercial, advertising or promotional purposes (the
"License"). The License shall be deemed effective as of the date CC0 was
applied by Affirmer to the Work. Should any part of the License for any
reason be judged legally invalid or ineffective under applicable law, such
partial invalidity or ineffectiveness shall not invalidate the remainder
of the License, and in such case Affirmer hereby affirms that he or she
will not (i) exercise any of his or her remaining Copyright and Related
Rights in the Work or (ii) assert any associated claims and causes of
action with respect to the Work, in either case contrary to Affirmer's
express Statement of Purpose.

4. Limitations and Disclaimers.

 a. No trademark or patent rights held by Affirmer are waived, abandoned,
    surrendered, licensed or otherwise affected by this document.
 b. Affirmer offers the Work as-is and makes no representations or
    warranties of any kind concerning the Work, express, implied,
    statutory or otherwise, including without limitation warranties of
    title, merchantability, fitness for a particular purpose, non
    infringement, or the absence of latent or other defects, accuracy, or
    the present or absence of errors, whether or not discoverable, all to
    the greatest extent permissible under applicable law.
 c. Affirmer disclaims responsibility for clearing rights of other persons
    that may apply to the Work or any use thereof, including without
    limitation any person's Copyright and Related Rights in the Work.
    Further, Affirmer disclaims responsibility for obtaining any necessary
    consents, permissions or other rights required for any use of the
    Work.
 d. Affirmer understands and acknowledges that Creative Commons is not a
    party to this document and has no duty or obligation with respect to
    this CC0 or use of the Work.
````

### Text 25: COPYING of aho-corasick

Used by: aho-corasick 1.1.5, byteorder 1.5.0, csv 1.4.0, csv-core 0.1.13, globset 0.4.21, jiff 1.0.2, jiff-core 1.0.1, memchr 2.8.3, same-file 1.0.6, walkdir 2.5.0, winapi-util 0.1.11

````text
This project is dual-licensed under the Unlicense and MIT licenses.

You may use this code under the terms of either license.
````

### Text 26: COPYING of bstr

Used by: bstr 1.13.1

````text
This project is licensed under either of

 * Apache License, Version 2.0, ([LICENSE-APACHE](LICENSE-APACHE) or
   https://www.apache.org/licenses/LICENSE-2.0)
 * MIT license ([LICENSE-MIT](LICENSE-MIT) or
   https://opensource.org/licenses/MIT)

at your option.
````

### Text 27: COPYING of gpu-descriptor

Used by: gpu-descriptor 0.3.2, gpu-descriptor-types 0.2.0

````text
Licensed under the Apache License, Version 2.0, <license/LICENSE-APACHE or
http://apache.org/licenses/LICENSE-2.0> or the MIT license <license/LICENSE-MIT or
http://opensource.org/licenses/MIT>, at your option. This file may not be
copied, modified, or distributed except according to those terms.
````

### Text 28: COPYING of siphasher

Used by: siphasher 1.0.4

````text
Copyright 2012-2016 The Rust Project Developers.
Copyright 2016-2026 Frank Denis.

Licensed under the Apache License, Version 2.0 <LICENSE-APACHE or
http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
<LICENSE-MIT or http://opensource.org/licenses/MIT>, at your
option.
````

### Text 29: COPYRIGHT of ambient-authority

Used by: ambient-authority 0.0.2

````text
Short version for non-lawyers:

`ambient-authority` is triple-licensed under Apache 2.0 with the LLVM Exception,
Apache 2.0, and MIT terms.


Longer version:

Copyrights in the `ambient-authority` project are retained by their contributors.
No copyright assignment is required to contribute to the `ambient-authority`
project.

Some files include code derived from Rust's `libstd`; see the comments in
the code for details.

Except as otherwise noted (below and/or in individual files), `ambient-authority`
is licensed under:

 - the Apache License, Version 2.0, with the LLVM Exception
   <LICENSE-Apache-2.0_WITH_LLVM-exception> or
   <http://llvm.org/foundation/relicensing/LICENSE.txt>
 - the Apache License, Version 2.0
   <LICENSE-APACHE> or
   <http://www.apache.org/licenses/LICENSE-2.0>,
 - or the MIT license
   <LICENSE-MIT> or
   <http://opensource.org/licenses/MIT>,

at your option.
````

### Text 30: COPYRIGHT of cairo-rs

Used by: cairo-rs 0.22.11, gdk-pixbuf 0.22.11, gdk4 0.11.5, gio 0.22.11, glib 0.22.11, graphene-rs 0.22.8, gsk4 0.11.5, gtk4 0.11.5, pango 0.22.9, pangocairo 0.22.9

````text
The gtk-rs Project is licensed under the MIT license, see the LICENSE file or
<http://opensource.org/licenses/MIT>.

Copyrights in the gtk-rs Project project are retained by their contributors.
No copyright assignment is required to contribute to the gtk-rs Project
project.

For full authorship information, see the version control history.

This project provides interoperability with various GNOME libraries but
doesn't distribute any parts of them. Distributing compiled libraries and
executables that link to those libraries may be subject to terms of the GNU
LGPL or other licenses. For more information check the license of each GNOME
library.
````

### Text 31: COPYRIGHT of cap-primitives

Used by: cap-primitives 4.0.3

````text
Short version for non-lawyers:

`cap-primitives` is triple-licensed under Apache 2.0 with the LLVM Exception,
Apache 2.0, and MIT terms.


Longer version:

Copyrights in the `cap-primitives` project are retained by their contributors.
No copyright assignment is required to contribute to the `cap-primitives`
project.

Some files include code derived from Rust's `libstd`; see the comments in
the code for details.

Except as otherwise noted (below and/or in individual files), `cap-primitives`
is licensed under:

 - the Apache License, Version 2.0, with the LLVM Exception
   <LICENSE-Apache-2.0_WITH_LLVM-exception> or
   <http://llvm.org/foundation/relicensing/LICENSE.txt>
 - the Apache License, Version 2.0
   <LICENSE-APACHE> or
   <http://www.apache.org/licenses/LICENSE-2.0>,
 - or the MIT license
   <LICENSE-MIT> or
   <http://opensource.org/licenses/MIT>,

at your option.
````

### Text 32: COPYRIGHT of cap-std

Used by: cap-std 4.0.3

````text
Short version for non-lawyers:

`cap-std` is triple-licensed under Apache 2.0 with the LLVM Exception,
Apache 2.0, and MIT terms.


Longer version:

Copyrights in the `cap-std` project are retained by their contributors.
No copyright assignment is required to contribute to the `cap-std`
project.

Some files include code derived from Rust's `libstd`; see the comments in
the code for details.

Except as otherwise noted (below and/or in individual files), `cap-std`
is licensed under:

 - the Apache License, Version 2.0, with the LLVM Exception
   <LICENSE-Apache-2.0_WITH_LLVM-exception> or
   <http://llvm.org/foundation/relicensing/LICENSE.txt>
 - the Apache License, Version 2.0
   <LICENSE-APACHE> or
   <http://www.apache.org/licenses/LICENSE-2.0>,
 - or the MIT license
   <LICENSE-MIT> or
   <http://opensource.org/licenses/MIT>,

at your option.
````

### Text 33: COPYRIGHT of encoding_rs

Used by: encoding\_rs 0.8.44

````text
encoding_rs is copyright Mozilla Foundation.

Licensed under the Apache License, Version 2.0
<LICENSE-APACHE or
https://www.apache.org/licenses/LICENSE-2.0> or the MIT
license <LICENSE-MIT or https://opensource.org/licenses/MIT>,
at your option. All files in the project carrying such
notice may not be copied, modified, or distributed except
according to those terms.

This crate includes data derived from the data files supplied
with the WHATWG Encoding Standard, which, when incorporated into
source code, are licensed under the BSD 3-Clause License
<LICENSE-WHATWG>.

Test code within encoding_rs is dedicated to the Public Domain when so
designated (see the individual files for PD/CC0-dedicated sections).
````

### Text 34: COPYRIGHT of fs-set-times

Used by: fs-set-times 0.20.3

````text
Short version for non-lawyers:

`fs-set-times` is triple-licensed under Apache 2.0 with the LLVM Exception,
Apache 2.0, and MIT terms.


Longer version:

Copyrights in the `fs-set-times` project are retained by their contributors.
No copyright assignment is required to contribute to the `fs-set-times`
project.

Some files include code derived from Rust's `libstd`; see the comments in
the code for details.

Except as otherwise noted (below and/or in individual files), `fs-set-times`
is licensed under:

 - the Apache License, Version 2.0, with the LLVM Exception
   <LICENSE-Apache-2.0_WITH_LLVM-exception> or
   <http://llvm.org/foundation/relicensing/LICENSE.txt>
 - the Apache License, Version 2.0
   <LICENSE-APACHE> or
   <http://www.apache.org/licenses/LICENSE-2.0>,
 - or the MIT license
   <LICENSE-MIT> or
   <http://opensource.org/licenses/MIT>,

at your option.
````

### Text 35: COPYRIGHT of gstreamer

Used by: gstreamer 0.25.4, gstreamer-app 0.25.2, gstreamer-app-sys 0.25.4, gstreamer-audio 0.25.4, gstreamer-audio-sys 0.25.4, gstreamer-base 0.25.4, gstreamer-base-sys 0.25.4, gstreamer-sys 0.25.4

````text
The gstreamer-rs project is dual-licensed under Apache 2.0 and MIT terms, with
the exception of the sys crates which are licensed only under the terms of the
MIT license.

Copyrights in the gstreamer-rs project are retained by their contributors. No
copyright assignment is required to contribute to the gstreamer-rs project.

Some files include explicit copyright notices and/or license notices. For full
authorship information, see the version control history.

Except as otherwise noted (below and/or in individual files), gstreamer-rs is
licensed under the Apache License, Version 2.0 <LICENSE-APACHE> or
<http://www.apache.org/licenses/LICENSE-2.0> or the MIT license <LICENSE-MIT>
or <http://opensource.org/licenses/MIT>, at your option.

All the sys crates (e.g. gstreamer/sys and gstreamer-base/sys) are licensed
only under the terms of the MIT license.

This project provides interoperability with various GStreamer libraries but
doesn't distribute any parts of them. Distributing compiled libraries and
executables that link to those libraries may be subject to terms of the GNU
LGPL or other licenses. For more information check the license of each
GStreamer library.
````

### Text 36: COPYRIGHT of io-extras

Used by: io-extras 0.19.0

````text
Short version for non-lawyers:

`io-extras` is triple-licensed under Apache 2.0 with the LLVM Exception,
Apache 2.0, and MIT terms.


Longer version:

Copyrights in the `io-extras` project are retained by their contributors.
No copyright assignment is required to contribute to the `io-extras`
project.

Some files include code derived from Rust's `libstd`; see the comments in
the code for details.

Except as otherwise noted (below and/or in individual files), `io-extras`
is licensed under:

 - the Apache License, Version 2.0, with the LLVM Exception
   <LICENSE-Apache-2.0_WITH_LLVM-exception> or
   <http://llvm.org/foundation/relicensing/LICENSE.txt>
 - the Apache License, Version 2.0
   <LICENSE-APACHE> or
   <http://www.apache.org/licenses/LICENSE-2.0>,
 - or the MIT license
   <LICENSE-MIT> or
   <http://opensource.org/licenses/MIT>,

at your option.
````

### Text 37: COPYRIGHT of io-lifetimes

Used by: io-lifetimes 2.0.4, io-lifetimes 3.0.1

````text
Short version for non-lawyers:

`io-lifetimes` is triple-licensed under Apache 2.0 with the LLVM Exception,
Apache 2.0, and MIT terms.

Longer version:

Copyrights in the `io-lifetimes` project are retained by their contributors.
No copyright assignment is required to contribute to the `io-lifetimes`
project.

Some files include code derived from Rust's `libstd`; see the comments in
the code for details.

Except as otherwise noted (below and/or in individual files), `io-lifetimes`
is licensed under:

 - the Apache License, Version 2.0, with the LLVM Exception
   <LICENSE-Apache-2.0_WITH_LLVM-exception> or
   <http://llvm.org/foundation/relicensing/LICENSE.txt>
 - the Apache License, Version 2.0
   <LICENSE-APACHE> or
   <http://www.apache.org/licenses/LICENSE-2.0>,
 - or the MIT license
   <LICENSE-MIT> or
   <http://opensource.org/licenses/MIT>,

at your option.
````

### Text 38: COPYRIGHT of linux-raw-sys

Used by: linux-raw-sys 0.12.1

````text
Short version for non-lawyers:

`linux-raw-sys` is triple-licensed under Apache 2.0 with the LLVM Exception,
Apache 2.0, and MIT terms.


Longer version:

Copyrights in the `linux-raw-sys` project are retained by their contributors.
No copyright assignment is required to contribute to the `linux-raw-sys`
project.

Some files include code derived from Rust's `libstd`; see the comments in
the code for details.

Except as otherwise noted (below and/or in individual files), `linux-raw-sys`
is licensed under:

 - the Apache License, Version 2.0, with the LLVM Exception
   <LICENSE-Apache-2.0_WITH_LLVM-exception> or
   <http://llvm.org/foundation/relicensing/LICENSE.txt>
 - the Apache License, Version 2.0
   <LICENSE-APACHE> or
   <http://www.apache.org/licenses/LICENSE-2.0>,
 - or the MIT license
   <LICENSE-MIT> or
   <http://opensource.org/licenses/MIT>,

at your option.
````

### Text 39: COPYRIGHT of process-wrap

Used by: process-wrap 10.0.1

````text
Short version for non-lawyers:

This project is dual-licensed under Apache 2.0 and MIT terms.


Longer version:

Copyrights in this project are retained by their contributors. No copyright
assignment is required to contribute.

Some files include explicit copyright notices and/or license notices.
For full authorship information, see the version control history.

Except as otherwise noted (below and/or in individual files), the project is
licensed under the Apache License, Version 2.0 <LICENSE-APACHE> or
<http://www.apache.org/licenses/LICENSE-2.0> or the MIT license <LICENSE-MIT>
or <http://opensource.org/licenses/MIT>, at your option.


The read2() method in src/std/core.rs is adapted from the read2()
function in the Rust stdlib at sys/unix/pipe.rs, copyright the Rust Contributors,
licensed under Apache 2.0 and MIT.
<https://github.com/rust-lang/rust/blob/c9aa2595d9ba2313bbfcc8e0244231baa9c5d9e0/library/std/src/sys/unix/pipe.rs#L76-L122>


The job_object() and resume_threads() methods in src/windows.rs are
adapted from the Windows™ version of the new() method in watchexec at
src/process.rs, copyright Matt Green, licensed under Apache 2.0 only.
<https://github.com/watchexec/watchexec/blob/07974e0d1411e79e653a5a5f610f923834628038/lib/src/process.rs#L305-L393>
````

### Text 40: COPYRIGHT of rand

Used by: rand 0.10.4, rand 0.9.5, rand\_chacha 0.9.0, rand\_core 0.9.5

````text
Copyrights in the Rand project are retained by their contributors. No
copyright assignment is required to contribute to the Rand project.

For full authorship information, see the version control history.

Except as otherwise noted (below and/or in individual files), Rand is
licensed under the Apache License, Version 2.0 <LICENSE-APACHE> or
<http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
<LICENSE-MIT> or <http://opensource.org/licenses/MIT>, at your option.

The Rand project includes code from the Rust project
published under these same licenses.
````

### Text 41: COPYRIGHT of rand_core

Used by: rand\_core 0.10.1

````text
Copyrights in the Rand project are retained by their contributors. No
copyright assignment is required to contribute to the Rand project.

For full authorship information, see the version control history.

Except as otherwise noted (below and/or in individual files), Rand is
licensed under the Apache License, Version 2.0 <LICENSE-APACHE> or
<http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
<LICENSE-MIT> or <http://opensource.org/licenses/MIT>, at your option.
````

### Text 42: COPYRIGHT of rustix

Used by: rustix 1.1.6

````text
Short version for non-lawyers:

`rustix` is triple-licensed under Apache 2.0 with the LLVM Exception,
Apache 2.0, and MIT terms.


Longer version:

Copyrights in the `rustix` project are retained by their contributors.
No copyright assignment is required to contribute to the `rustix`
project.

Some files include code derived from Rust's `libstd`; see the comments in
the code for details.

Except as otherwise noted (below and/or in individual files), `rustix`
is licensed under:

 - the Apache License, Version 2.0, with the LLVM Exception
   <LICENSE-Apache-2.0_WITH_LLVM-exception> or
   <http://llvm.org/foundation/relicensing/LICENSE.txt>
 - the Apache License, Version 2.0
   <LICENSE-APACHE> or
   <http://www.apache.org/licenses/LICENSE-2.0>,
 - or the MIT license
   <LICENSE-MIT> or
   <http://opensource.org/licenses/MIT>,

at your option.
````

### Text 43: COPYRIGHT of rustix-linux-procfs

Used by: rustix-linux-procfs 0.1.1

````text
Short version for non-lawyers:

`rustix-linux-procfs` is triple-licensed under Apache 2.0 with the LLVM Exception,
Apache 2.0, and MIT terms.


Longer version:

Copyrights in the `rustix-linux-procfs` project are retained by their contributors.
No copyright assignment is required to contribute to the `rustix-linux-procfs`
project.

Some files include code derived from Rust's `libstd`; see the comments in
the code for details.

Except as otherwise noted (below and/or in individual files), `rustix-linux-procfs`
is licensed under:

 - the Apache License, Version 2.0, with the LLVM Exception
   <LICENSE-Apache-2.0_WITH_LLVM-exception> or
   <http://llvm.org/foundation/relicensing/LICENSE.txt>
 - the Apache License, Version 2.0
   <LICENSE-APACHE> or
   <http://www.apache.org/licenses/LICENSE-2.0>,
 - or the MIT license
   <LICENSE-MIT> or
   <http://opensource.org/licenses/MIT>,

at your option.
````

### Text 44: COPYRIGHT of unicode-bidi

Used by: unicode-bidi 0.3.18

````text
This project is copyright 2015, The Servo Project Developers (given in the
file AUTHORS).

Licensed under the Apache License, Version 2.0 <LICENSE-APACHE or
http://www.apache.org/licenses/LICENSE-2.0> or the MIT license <LICENSE-MIT or
http://opensource.org/licenses/MIT>, at your option. All files in the project
carrying such notice may not be copied, modified, or distributed except
according to those terms.
````

### Text 45: COPYRIGHT of unicode-id

Used by: unicode-id 0.3.7, unicode-normalization 0.1.26, unicode-properties 0.1.5, unicode-segmentation 1.13.3, unicode-width 0.2.3

````text
Licensed under the Apache License, Version 2.0
<LICENSE-APACHE or
http://www.apache.org/licenses/LICENSE-2.0> or the MIT
license <LICENSE-MIT or http://opensource.org/licenses/MIT>,
at your option. All files in the project carrying such
notice may not be copied, modified, or distributed except
according to those terms.
````

### Text 46: COPYRIGHT of utf8_iter

Used by: utf8\_iter 1.1.0

````text
Copyright Mozilla Foundation

Licensed under the Apache License (Version 2.0), or the MIT license,
(the "Licenses") at your option. You may not use this file except in
compliance with one of the Licenses. You may obtain copies of the
Licenses at:

   https://www.apache.org/licenses/LICENSE-2.0
   https://opensource.org/licenses/MIT

Unless required by applicable law or agreed to in writing, software
distributed under the Licenses is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the Licenses for the specific language governing permissions and
limitations under the Licenses.

--

Test code is dedicated to the Public Domain when so designated (see
the individual files for PD/CC0-dedicated sections).

--

The implementation for Utf8CharIndices was adapted from the
CharIndices implementation of the Rust standard library at revision
ab32548539ec38a939c1b58599249f3b54130026
(https://github.com/rust-lang/rust/blob/ab32548539ec38a939c1b58599249f3b54130026/library/core/src/str/iter.rs).

Excerpt from https://github.com/rust-lang/rust/blob/ab32548539ec38a939c1b58599249f3b54130026/COPYRIGHT ,
which refers to
https://github.com/rust-lang/rust/blob/ab32548539ec38a939c1b58599249f3b54130026/LICENSE-APACHE
and
https://github.com/rust-lang/rust/blob/ab32548539ec38a939c1b58599249f3b54130026/LICENSE-MIT
:

For full authorship information, see the version control history or
https://thanks.rust-lang.org

Except as otherwise noted (below and/or in individual files), Rust is
licensed under the Apache License, Version 2.0 <LICENSE-APACHE> or
<http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
<LICENSE-MIT> or <http://opensource.org/licenses/MIT>, at your option.
````

### Text 47: COPYRIGHT of utf_types

Used by: utf\_types 1.0.0

````text
Copyright Mozilla Foundation

Licensed under the Apache License (Version 2.0), or the MIT license,
(the "Licenses") at your option. You may not use this file except in
compliance with one of the Licenses. You may obtain copies of the
Licenses at:

   https://www.apache.org/licenses/LICENSE-2.0
   https://opensource.org/licenses/MIT

Unless required by applicable law or agreed to in writing, software
distributed under the Licenses is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the Licenses for the specific language governing permissions and
limitations under the Licenses.

--

Test code is dedicated to the Public Domain when so designated (see
the individual files for PD/CC0-dedicated sections).
````

### Text 48: Community Data License Agreement Permissive 2.0

Used by: webpki-roots 0.26.11, webpki-roots 1.0.12

````text
# Community Data License Agreement - Permissive - Version 2.0

This is the Community Data License Agreement - Permissive, Version
2.0 (the "agreement"). Data Provider(s) and Data Recipient(s) agree
as follows:

## 1. Provision of the Data

1.1. A Data Recipient may use, modify, and share the Data made
available by Data Provider(s) under this agreement if that Data
Recipient follows the terms of this agreement.

1.2. This agreement does not impose any restriction on a Data
Recipient's use, modification, or sharing of any portions of the
Data that are in the public domain or that may be used, modified,
or shared under any other legal exception or limitation.

## 2. Conditions for Sharing Data

2.1. A Data Recipient may share Data, with or without modifications, so
long as the Data Recipient makes available the text of this agreement
with the shared Data.

## 3. No Restrictions on Results

3.1. This agreement does not impose any restriction or obligations
with respect to the use, modification, or sharing of Results.

## 4. No Warranty; Limitation of Liability

4.1. All Data Recipients receive the Data subject to the following
terms:

THE DATA IS PROVIDED ON AN "AS IS" BASIS, WITHOUT REPRESENTATIONS,
WARRANTIES OR CONDITIONS OF ANY KIND, EITHER EXPRESS OR IMPLIED
INCLUDING, WITHOUT LIMITATION, ANY WARRANTIES OR CONDITIONS OF TITLE,
NON-INFRINGEMENT, MERCHANTABILITY OR FITNESS FOR A PARTICULAR PURPOSE.

NO DATA PROVIDER SHALL HAVE ANY LIABILITY FOR ANY DIRECT, INDIRECT,
INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING
WITHOUT LIMITATION LOST PROFITS), HOWEVER CAUSED AND ON ANY THEORY OF
LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING
NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE DATA OR RESULTS,
EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGES.

## 5. Definitions

5.1. "Data" means the material received by a Data Recipient under
this agreement.

5.2. "Data Provider" means any person who is the source of Data
provided under this agreement and in reliance on a Data Recipient's
agreement to its terms.

5.3. "Data Recipient" means any person who receives Data directly
or indirectly from a Data Provider and agrees to the terms of this
agreement.

5.4. "Results" means any outcome obtained by computational analysis
of Data, including for example machine learning models and models'
insights.
````

### Text 49: GNU Lesser General Public License 2.1

Used by: libfuse 3.15.0 (in the AppImage runtime, modified)

````text
                  GNU LESSER GENERAL PUBLIC LICENSE
                       Version 2.1, February 1999

 Copyright (C) 1991, 1999 Free Software Foundation, Inc.
 51 Franklin Street, Fifth Floor, Boston, MA  02110-1301  USA
 Everyone is permitted to copy and distribute verbatim copies
 of this license document, but changing it is not allowed.

[This is the first released version of the Lesser GPL.  It also counts
 as the successor of the GNU Library Public License, version 2, hence
 the version number 2.1.]

                            Preamble

  The licenses for most software are designed to take away your
freedom to share and change it.  By contrast, the GNU General Public
Licenses are intended to guarantee your freedom to share and change
free software--to make sure the software is free for all its users.

  This license, the Lesser General Public License, applies to some
specially designated software packages--typically libraries--of the
Free Software Foundation and other authors who decide to use it.  You
can use it too, but we suggest you first think carefully about whether
this license or the ordinary General Public License is the better
strategy to use in any particular case, based on the explanations below.

  When we speak of free software, we are referring to freedom of use,
not price.  Our General Public Licenses are designed to make sure that
you have the freedom to distribute copies of free software (and charge
for this service if you wish); that you receive source code or can get
it if you want it; that you can change the software and use pieces of
it in new free programs; and that you are informed that you can do
these things.

  To protect your rights, we need to make restrictions that forbid
distributors to deny you these rights or to ask you to surrender these
rights.  These restrictions translate to certain responsibilities for
you if you distribute copies of the library or if you modify it.

  For example, if you distribute copies of the library, whether gratis
or for a fee, you must give the recipients all the rights that we gave
you.  You must make sure that they, too, receive or can get the source
code.  If you link other code with the library, you must provide
complete object files to the recipients, so that they can relink them
with the library after making changes to the library and recompiling
it.  And you must show them these terms so they know their rights.

  We protect your rights with a two-step method: (1) we copyright the
library, and (2) we offer you this license, which gives you legal
permission to copy, distribute and/or modify the library.

  To protect each distributor, we want to make it very clear that
there is no warranty for the free library.  Also, if the library is
modified by someone else and passed on, the recipients should know
that what they have is not the original version, so that the original
author's reputation will not be affected by problems that might be
introduced by others.

  Finally, software patents pose a constant threat to the existence of
any free program.  We wish to make sure that a company cannot
effectively restrict the users of a free program by obtaining a
restrictive license from a patent holder.  Therefore, we insist that
any patent license obtained for a version of the library must be
consistent with the full freedom of use specified in this license.

  Most GNU software, including some libraries, is covered by the
ordinary GNU General Public License.  This license, the GNU Lesser
General Public License, applies to certain designated libraries, and
is quite different from the ordinary General Public License.  We use
this license for certain libraries in order to permit linking those
libraries into non-free programs.

  When a program is linked with a library, whether statically or using
a shared library, the combination of the two is legally speaking a
combined work, a derivative of the original library.  The ordinary
General Public License therefore permits such linking only if the
entire combination fits its criteria of freedom.  The Lesser General
Public License permits more lax criteria for linking other code with
the library.

  We call this license the "Lesser" General Public License because it
does Less to protect the user's freedom than the ordinary General
Public License.  It also provides other free software developers Less
of an advantage over competing non-free programs.  These disadvantages
are the reason we use the ordinary General Public License for many
libraries.  However, the Lesser license provides advantages in certain
special circumstances.

  For example, on rare occasions, there may be a special need to
encourage the widest possible use of a certain library, so that it becomes
a de-facto standard.  To achieve this, non-free programs must be
allowed to use the library.  A more frequent case is that a free
library does the same job as widely used non-free libraries.  In this
case, there is little to gain by limiting the free library to free
software only, so we use the Lesser General Public License.

  In other cases, permission to use a particular library in non-free
programs enables a greater number of people to use a large body of
free software.  For example, permission to use the GNU C Library in
non-free programs enables many more people to use the whole GNU
operating system, as well as its variant, the GNU/Linux operating
system.

  Although the Lesser General Public License is Less protective of the
users' freedom, it does ensure that the user of a program that is
linked with the Library has the freedom and the wherewithal to run
that program using a modified version of the Library.

  The precise terms and conditions for copying, distribution and
modification follow.  Pay close attention to the difference between a
"work based on the library" and a "work that uses the library".  The
former contains code derived from the library, whereas the latter must
be combined with the library in order to run.

                  GNU LESSER GENERAL PUBLIC LICENSE
   TERMS AND CONDITIONS FOR COPYING, DISTRIBUTION AND MODIFICATION

  0. This License Agreement applies to any software library or other
program which contains a notice placed by the copyright holder or
other authorized party saying it may be distributed under the terms of
this Lesser General Public License (also called "this License").
Each licensee is addressed as "you".

  A "library" means a collection of software functions and/or data
prepared so as to be conveniently linked with application programs
(which use some of those functions and data) to form executables.

  The "Library", below, refers to any such software library or work
which has been distributed under these terms.  A "work based on the
Library" means either the Library or any derivative work under
copyright law: that is to say, a work containing the Library or a
portion of it, either verbatim or with modifications and/or translated
straightforwardly into another language.  (Hereinafter, translation is
included without limitation in the term "modification".)

  "Source code" for a work means the preferred form of the work for
making modifications to it.  For a library, complete source code means
all the source code for all modules it contains, plus any associated
interface definition files, plus the scripts used to control compilation
and installation of the library.

  Activities other than copying, distribution and modification are not
covered by this License; they are outside its scope.  The act of
running a program using the Library is not restricted, and output from
such a program is covered only if its contents constitute a work based
on the Library (independent of the use of the Library in a tool for
writing it).  Whether that is true depends on what the Library does
and what the program that uses the Library does.

  1. You may copy and distribute verbatim copies of the Library's
complete source code as you receive it, in any medium, provided that
you conspicuously and appropriately publish on each copy an
appropriate copyright notice and disclaimer of warranty; keep intact
all the notices that refer to this License and to the absence of any
warranty; and distribute a copy of this License along with the
Library.

  You may charge a fee for the physical act of transferring a copy,
and you may at your option offer warranty protection in exchange for a
fee.

  2. You may modify your copy or copies of the Library or any portion
of it, thus forming a work based on the Library, and copy and
distribute such modifications or work under the terms of Section 1
above, provided that you also meet all of these conditions:

    a) The modified work must itself be a software library.

    b) You must cause the files modified to carry prominent notices
    stating that you changed the files and the date of any change.

    c) You must cause the whole of the work to be licensed at no
    charge to all third parties under the terms of this License.

    d) If a facility in the modified Library refers to a function or a
    table of data to be supplied by an application program that uses
    the facility, other than as an argument passed when the facility
    is invoked, then you must make a good faith effort to ensure that,
    in the event an application does not supply such function or
    table, the facility still operates, and performs whatever part of
    its purpose remains meaningful.

    (For example, a function in a library to compute square roots has
    a purpose that is entirely well-defined independent of the
    application.  Therefore, Subsection 2d requires that any
    application-supplied function or table used by this function must
    be optional: if the application does not supply it, the square
    root function must still compute square roots.)

These requirements apply to the modified work as a whole.  If
identifiable sections of that work are not derived from the Library,
and can be reasonably considered independent and separate works in
themselves, then this License, and its terms, do not apply to those
sections when you distribute them as separate works.  But when you
distribute the same sections as part of a whole which is a work based
on the Library, the distribution of the whole must be on the terms of
this License, whose permissions for other licensees extend to the
entire whole, and thus to each and every part regardless of who wrote
it.

Thus, it is not the intent of this section to claim rights or contest
your rights to work written entirely by you; rather, the intent is to
exercise the right to control the distribution of derivative or
collective works based on the Library.

In addition, mere aggregation of another work not based on the Library
with the Library (or with a work based on the Library) on a volume of
a storage or distribution medium does not bring the other work under
the scope of this License.

  3. You may opt to apply the terms of the ordinary GNU General Public
License instead of this License to a given copy of the Library.  To do
this, you must alter all the notices that refer to this License, so
that they refer to the ordinary GNU General Public License, version 2,
instead of to this License.  (If a newer version than version 2 of the
ordinary GNU General Public License has appeared, then you can specify
that version instead if you wish.)  Do not make any other change in
these notices.

  Once this change is made in a given copy, it is irreversible for
that copy, so the ordinary GNU General Public License applies to all
subsequent copies and derivative works made from that copy.

  This option is useful when you wish to copy part of the code of
the Library into a program that is not a library.

  4. You may copy and distribute the Library (or a portion or
derivative of it, under Section 2) in object code or executable form
under the terms of Sections 1 and 2 above provided that you accompany
it with the complete corresponding machine-readable source code, which
must be distributed under the terms of Sections 1 and 2 above on a
medium customarily used for software interchange.

  If distribution of object code is made by offering access to copy
from a designated place, then offering equivalent access to copy the
source code from the same place satisfies the requirement to
distribute the source code, even though third parties are not
compelled to copy the source along with the object code.

  5. A program that contains no derivative of any portion of the
Library, but is designed to work with the Library by being compiled or
linked with it, is called a "work that uses the Library".  Such a
work, in isolation, is not a derivative work of the Library, and
therefore falls outside the scope of this License.

  However, linking a "work that uses the Library" with the Library
creates an executable that is a derivative of the Library (because it
contains portions of the Library), rather than a "work that uses the
library".  The executable is therefore covered by this License.
Section 6 states terms for distribution of such executables.

  When a "work that uses the Library" uses material from a header file
that is part of the Library, the object code for the work may be a
derivative work of the Library even though the source code is not.
Whether this is true is especially significant if the work can be
linked without the Library, or if the work is itself a library.  The
threshold for this to be true is not precisely defined by law.

  If such an object file uses only numerical parameters, data
structure layouts and accessors, and small macros and small inline
functions (ten lines or less in length), then the use of the object
file is unrestricted, regardless of whether it is legally a derivative
work.  (Executables containing this object code plus portions of the
Library will still fall under Section 6.)

  Otherwise, if the work is a derivative of the Library, you may
distribute the object code for the work under the terms of Section 6.
Any executables containing that work also fall under Section 6,
whether or not they are linked directly with the Library itself.

  6. As an exception to the Sections above, you may also combine or
link a "work that uses the Library" with the Library to produce a
work containing portions of the Library, and distribute that work
under terms of your choice, provided that the terms permit
modification of the work for the customer's own use and reverse
engineering for debugging such modifications.

  You must give prominent notice with each copy of the work that the
Library is used in it and that the Library and its use are covered by
this License.  You must supply a copy of this License.  If the work
during execution displays copyright notices, you must include the
copyright notice for the Library among them, as well as a reference
directing the user to the copy of this License.  Also, you must do one
of these things:

    a) Accompany the work with the complete corresponding
    machine-readable source code for the Library including whatever
    changes were used in the work (which must be distributed under
    Sections 1 and 2 above); and, if the work is an executable linked
    with the Library, with the complete machine-readable "work that
    uses the Library", as object code and/or source code, so that the
    user can modify the Library and then relink to produce a modified
    executable containing the modified Library.  (It is understood
    that the user who changes the contents of definitions files in the
    Library will not necessarily be able to recompile the application
    to use the modified definitions.)

    b) Use a suitable shared library mechanism for linking with the
    Library.  A suitable mechanism is one that (1) uses at run time a
    copy of the library already present on the user's computer system,
    rather than copying library functions into the executable, and (2)
    will operate properly with a modified version of the library, if
    the user installs one, as long as the modified version is
    interface-compatible with the version that the work was made with.

    c) Accompany the work with a written offer, valid for at
    least three years, to give the same user the materials
    specified in Subsection 6a, above, for a charge no more
    than the cost of performing this distribution.

    d) If distribution of the work is made by offering access to copy
    from a designated place, offer equivalent access to copy the above
    specified materials from the same place.

    e) Verify that the user has already received a copy of these
    materials or that you have already sent this user a copy.

  For an executable, the required form of the "work that uses the
Library" must include any data and utility programs needed for
reproducing the executable from it.  However, as a special exception,
the materials to be distributed need not include anything that is
normally distributed (in either source or binary form) with the major
components (compiler, kernel, and so on) of the operating system on
which the executable runs, unless that component itself accompanies
the executable.

  It may happen that this requirement contradicts the license
restrictions of other proprietary libraries that do not normally
accompany the operating system.  Such a contradiction means you cannot
use both them and the Library together in an executable that you
distribute.

  7. You may place library facilities that are a work based on the
Library side-by-side in a single library together with other library
facilities not covered by this License, and distribute such a combined
library, provided that the separate distribution of the work based on
the Library and of the other library facilities is otherwise
permitted, and provided that you do these two things:

    a) Accompany the combined library with a copy of the same work
    based on the Library, uncombined with any other library
    facilities.  This must be distributed under the terms of the
    Sections above.

    b) Give prominent notice with the combined library of the fact
    that part of it is a work based on the Library, and explaining
    where to find the accompanying uncombined form of the same work.

  8. You may not copy, modify, sublicense, link with, or distribute
the Library except as expressly provided under this License.  Any
attempt otherwise to copy, modify, sublicense, link with, or
distribute the Library is void, and will automatically terminate your
rights under this License.  However, parties who have received copies,
or rights, from you under this License will not have their licenses
terminated so long as such parties remain in full compliance.

  9. You are not required to accept this License, since you have not
signed it.  However, nothing else grants you permission to modify or
distribute the Library or its derivative works.  These actions are
prohibited by law if you do not accept this License.  Therefore, by
modifying or distributing the Library (or any work based on the
Library), you indicate your acceptance of this License to do so, and
all its terms and conditions for copying, distributing or modifying
the Library or works based on it.

  10. Each time you redistribute the Library (or any work based on the
Library), the recipient automatically receives a license from the
original licensor to copy, distribute, link with or modify the Library
subject to these terms and conditions.  You may not impose any further
restrictions on the recipients' exercise of the rights granted herein.
You are not responsible for enforcing compliance by third parties with
this License.

  11. If, as a consequence of a court judgment or allegation of patent
infringement or for any other reason (not limited to patent issues),
conditions are imposed on you (whether by court order, agreement or
otherwise) that contradict the conditions of this License, they do not
excuse you from the conditions of this License.  If you cannot
distribute so as to satisfy simultaneously your obligations under this
License and any other pertinent obligations, then as a consequence you
may not distribute the Library at all.  For example, if a patent
license would not permit royalty-free redistribution of the Library by
all those who receive copies directly or indirectly through you, then
the only way you could satisfy both it and this License would be to
refrain entirely from distribution of the Library.

If any portion of this section is held invalid or unenforceable under any
particular circumstance, the balance of the section is intended to apply,
and the section as a whole is intended to apply in other circumstances.

It is not the purpose of this section to induce you to infringe any
patents or other property right claims or to contest validity of any
such claims; this section has the sole purpose of protecting the
integrity of the free software distribution system which is
implemented by public license practices.  Many people have made
generous contributions to the wide range of software distributed
through that system in reliance on consistent application of that
system; it is up to the author/donor to decide if he or she is willing
to distribute software through any other system and a licensee cannot
impose that choice.

This section is intended to make thoroughly clear what is believed to
be a consequence of the rest of this License.

  12. If the distribution and/or use of the Library is restricted in
certain countries either by patents or by copyrighted interfaces, the
original copyright holder who places the Library under this License may add
an explicit geographical distribution limitation excluding those countries,
so that distribution is permitted only in or among countries not thus
excluded.  In such case, this License incorporates the limitation as if
written in the body of this License.

  13. The Free Software Foundation may publish revised and/or new
versions of the Lesser General Public License from time to time.
Such new versions will be similar in spirit to the present version,
but may differ in detail to address new problems or concerns.

Each version is given a distinguishing version number.  If the Library
specifies a version number of this License which applies to it and
"any later version", you have the option of following the terms and
conditions either of that version or of any later version published by
the Free Software Foundation.  If the Library does not specify a
license version number, you may choose any version ever published by
the Free Software Foundation.

  14. If you wish to incorporate parts of the Library into other free
programs whose distribution conditions are incompatible with these,
write to the author to ask for permission.  For software which is
copyrighted by the Free Software Foundation, write to the Free
Software Foundation; we sometimes make exceptions for this.  Our
decision will be guided by the two goals of preserving the free status
of all derivatives of our free software and of promoting the sharing
and reuse of software generally.

                            NO WARRANTY

  15. BECAUSE THE LIBRARY IS LICENSED FREE OF CHARGE, THERE IS NO
WARRANTY FOR THE LIBRARY, TO THE EXTENT PERMITTED BY APPLICABLE LAW.
EXCEPT WHEN OTHERWISE STATED IN WRITING THE COPYRIGHT HOLDERS AND/OR
OTHER PARTIES PROVIDE THE LIBRARY "AS IS" WITHOUT WARRANTY OF ANY
KIND, EITHER EXPRESSED OR IMPLIED, INCLUDING, BUT NOT LIMITED TO, THE
IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR
PURPOSE.  THE ENTIRE RISK AS TO THE QUALITY AND PERFORMANCE OF THE
LIBRARY IS WITH YOU.  SHOULD THE LIBRARY PROVE DEFECTIVE, YOU ASSUME
THE COST OF ALL NECESSARY SERVICING, REPAIR OR CORRECTION.

  16. IN NO EVENT UNLESS REQUIRED BY APPLICABLE LAW OR AGREED TO IN
WRITING WILL ANY COPYRIGHT HOLDER, OR ANY OTHER PARTY WHO MAY MODIFY
AND/OR REDISTRIBUTE THE LIBRARY AS PERMITTED ABOVE, BE LIABLE TO YOU
FOR DAMAGES, INCLUDING ANY GENERAL, SPECIAL, INCIDENTAL OR
CONSEQUENTIAL DAMAGES ARISING OUT OF THE USE OR INABILITY TO USE THE
LIBRARY (INCLUDING BUT NOT LIMITED TO LOSS OF DATA OR DATA BEING
RENDERED INACCURATE OR LOSSES SUSTAINED BY YOU OR THIRD PARTIES OR A
FAILURE OF THE LIBRARY TO OPERATE WITH ANY OTHER SOFTWARE), EVEN IF
SUCH HOLDER OR OTHER PARTY HAS BEEN ADVISED OF THE POSSIBILITY OF SUCH
DAMAGES.

                     END OF TERMS AND CONDITIONS

           How to Apply These Terms to Your New Libraries

  If you develop a new library, and you want it to be of the greatest
possible use to the public, we recommend making it free software that
everyone can redistribute and change.  You can do so by permitting
redistribution under these terms (or, alternatively, under the terms of the
ordinary General Public License).

  To apply these terms, attach the following notices to the library.  It is
safest to attach them to the start of each source file to most effectively
convey the exclusion of warranty; and each file should have at least the
"copyright" line and a pointer to where the full notice is found.

    <one line to give the library's name and a brief idea of what it does.>
    Copyright (C) <year>  <name of author>

    This library is free software; you can redistribute it and/or
    modify it under the terms of the GNU Lesser General Public
    License as published by the Free Software Foundation; either
    version 2.1 of the License, or (at your option) any later version.

    This library is distributed in the hope that it will be useful,
    but WITHOUT ANY WARRANTY; without even the implied warranty of
    MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the GNU
    Lesser General Public License for more details.

    You should have received a copy of the GNU Lesser General Public
    License along with this library; if not, write to the Free Software
    Foundation, Inc., 51 Franklin Street, Fifth Floor, Boston, MA  02110-1301  USA

Also add information on how to contact you by electronic and paper mail.

You should also get your employer (if you work as a programmer) or your
school, if any, to sign a "copyright disclaimer" for the library, if
necessary.  Here is a sample; alter the names:

  Yoyodyne, Inc., hereby disclaims all copyright interest in the
  library `Frob' (a library for tweaking knobs) written by James Random Hacker.

  <signature of Ty Coon>, 1 April 1990
  Ty Coon, President of Vice

That's all there is to it!
````

### Text 50: ISC License

Used by: hyper-rustls 0.27.10, rustls 0.23.46, rustls-native-certs 0.8.5

````text
ISC License (ISC)

Permission to use, copy, modify, and/or distribute this software for
any purpose with or without fee is hereby granted, provided that the
above copyright notice and this permission notice appear in all copies.

THE SOFTWARE IS PROVIDED "AS IS" AND THE AUTHOR DISCLAIMS ALL
WARRANTIES WITH REGARD TO THIS SOFTWARE INCLUDING ALL IMPLIED
WARRANTIES OF MERCHANTABILITY AND FITNESS. IN NO EVENT SHALL THE
AUTHOR BE LIABLE FOR ANY SPECIAL, DIRECT, INDIRECT, OR CONSEQUENTIAL
DAMAGES OR ANY DAMAGES WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR
PROFITS, WHETHER IN AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS
ACTION, ARISING OUT OF OR IN CONNECTION WITH THE USE OR PERFORMANCE OF
THIS SOFTWARE.
````

### Text 51: ISC License

Used by: libloading 0.8.9, ring 0.17.14

````text
Permission to use, copy, modify, and/or distribute this software for any purpose with or without
fee is hereby granted, provided that the above copyright notice and this permission notice appear
in all copies.

THE SOFTWARE IS PROVIDED "AS IS" AND THE AUTHOR DISCLAIMS ALL WARRANTIES WITH REGARD TO THIS
SOFTWARE INCLUDING ALL IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS. IN NO EVENT SHALL THE
AUTHOR BE LIABLE FOR ANY SPECIAL, DIRECT, INDIRECT, OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES
WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS, WHETHER IN AN ACTION OF CONTRACT,
NEGLIGENCE OR OTHER TORTIOUS ACTION, ARISING OUT OF OR IN CONNECTION WITH THE USE OR PERFORMANCE OF
THIS SOFTWARE.
````

### Text 52: ISC License

Used by: rustls-webpki 0.103.17

````text
Except as otherwise noted, this project is licensed under the following
(ISC-style) terms:

Copyright 2015 Brian Smith.

Permission to use, copy, modify, and/or distribute this software for any
purpose with or without fee is hereby granted, provided that the above
copyright notice and this permission notice appear in all copies.

THE SOFTWARE IS PROVIDED "AS IS" AND THE AUTHORS DISCLAIM ALL WARRANTIES
WITH REGARD TO THIS SOFTWARE INCLUDING ALL IMPLIED WARRANTIES OF
MERCHANTABILITY AND FITNESS. IN NO EVENT SHALL THE AUTHORS BE LIABLE FOR
ANY SPECIAL, DIRECT, INDIRECT, OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES
WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS, WHETHER IN AN
ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION, ARISING OUT OF
OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THIS SOFTWARE.

The files under third-party/chromium are licensed as described in
third-party/chromium/LICENSE.
````

### Text 53: ISC License

Used by: untrusted 0.9.0

````text
// Copyright 2015-2016 Brian Smith.
//
// Permission to use, copy, modify, and/or distribute this software for any
// purpose with or without fee is hereby granted, provided that the above
// copyright notice and this permission notice appear in all copies.
//
// THE SOFTWARE IS PROVIDED "AS IS" AND THE AUTHORS DISCLAIM ALL WARRANTIES
// WITH REGARD TO THIS SOFTWARE INCLUDING ALL IMPLIED WARRANTIES OF
// MERCHANTABILITY AND FITNESS. IN NO EVENT SHALL THE AUTHORS BE LIABLE FOR
// ANY SPECIAL, DIRECT, INDIRECT, OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES
// WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS, WHETHER IN AN
// ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION, ARISING OUT OF
// OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THIS SOFTWARE.
````

### Text 54: Inno Setup License

Used by: Inno Setup

````text
Inno Setup License
==================

Except where otherwise noted, all of the documentation and software included in the Inno
Setup package is copyrighted by Jordan Russell.

Copyright (C) 1997-2026 Jordan Russell. All rights reserved.
Portions Copyright (C) 2000-2026 Martijn Laan. All rights reserved.

This software is provided "as-is," without any express or implied warranty. In no event shall
the author be held liable for any damages arising from the use of this software.

Permission is granted to anyone to use this software for any purpose, including commercial
applications, and to alter and redistribute it, provided that the following conditions are met:

1. All redistributions of source code files must retain all copyright notices that are currently
   in place, and this list of conditions without modification.

2. All redistributions in binary form must retain all occurrences of the above copyright notice
   and web site addresses that are currently in place (for example, in the About boxes).

3. The origin of this software must not be misrepresented; you must not claim that you wrote
   the original software. If you use this software to distribute a product, an acknowledgment
   in the product documentation would be appreciated but is not required.

4. Modified versions in source or binary form must be plainly marked as such, and must not
   be misrepresented as being the original software.


Jordan Russell
jr-2020 AT jrsoftware.org
https://jrsoftware.org/
````

### Text 55: LICENSE of ring

Used by: ring 0.17.14

````text
*ring* uses an "ISC" license, like BoringSSL used to use, for new code
files. See LICENSE-other-bits for the text of that license.

See LICENSE-BoringSSL for code that was sourced from BoringSSL under the
Apache 2.0 license. Some code that was sourced from BoringSSL under the ISC
license. In each case, the license info is at the top of the file.

See src/polyfill/once_cell/LICENSE-APACHE and src/polyfill/once_cell/LICENSE-MIT
for the license to code that was sourced from the once_cell project.
````

### Text 56: LICENSE of ring

Used by: ring 0.17.14

````text
The Apache License, Version 2.0 (Apache-2.0)

Copyright 2015-2020 the fiat-crypto authors (see the AUTHORS file)

Licensed under the Apache License, Version 2.0 (the "License");
you may not use this file except in compliance with the License.
You may obtain a copy of the License at

    http://www.apache.org/licenses/LICENSE-2.0

Unless required by applicable law or agreed to in writing, software
distributed under the License is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the License for the specific language governing permissions and
limitations under the License.
````

### Text 57: LICENSE of rustls-native-certs

Used by: rustls-native-certs 0.8.5

````text
Rustls is distributed under the following three licenses:

- Apache License version 2.0.
- MIT license.
- ISC license.

These are included as LICENSE-APACHE, LICENSE-MIT and LICENSE-ISC
respectively.  You may use this software under the terms of any
of these licenses, at your option.
````

### Text 58: LICENSE of two-face

Used by: two-face 0.4.5

````text
Copyright 2014-2015 Manas Technology Solutions.

Licensed under the Apache License, Version 2.0 (the "License");
you may not use this file except in compliance with the License.
You may obtain a copy of the License at

    http://www.apache.org/licenses/LICENSE-2.0

Unless required by applicable law or agreed to in writing, software
distributed under the License is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the License for the specific language governing permissions and
limitations under the License.
````

### Text 59: LICENSE of two-face

Used by: two-face 0.4.5

````text
   Sublime Text - syntax highlighting and snippets

   Copyright 2014-2015 SaltStack Team

   Licensed under the Apache License, Version 2.0 (the "License");
   you may not use this file except in compliance with the License.
   You may obtain a copy of the License at

       http://www.apache.org/licenses/LICENSE-2.0

   Unless required by applicable law or agreed to in writing, software
   distributed under the License is distributed on an "AS IS" BASIS,
   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
   See the License for the specific language governing permissions and
   limitations under the License.
````

### Text 60: LICENSE of typenum

Used by: typenum 1.20.1

````text
MIT OR Apache-2.0
````

### Text 61: LICENSE-THIRD-PARTY of parking

Used by: parking 2.2.1

````text
===============================================================================

Copyright 2014-2020 The Rust Project Developers

Licensed under the Apache License, Version 2.0 <LICENSE-APACHE or
http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
<LICENSE-MIT or http://opensource.org/licenses/MIT>, at your
option. All files in the project carrying such notice may not be
copied, modified, or distributed except according to those terms.
````

### Text 62: LICENSE.md of block2

Used by: block2 0.6.2, dispatch2 0.3.1, objc2 0.6.5, objc2-app-kit 0.3.2, objc2-core-foundation 0.3.2, objc2-core-graphics 0.3.2, objc2-core-text 0.3.2, objc2-encode 4.1.0, objc2-foundation 0.3.2, objc2-image-io 0.3.2, objc2-io-kit 0.3.2, objc2-io-surface 0.3.2, objc2-metal 0.3.2, objc2-quartz-core 0.3.2

````text
# License

The licensing of these crates is a bit complicated:
- The crates `objc2`, `block2`, `objc2-foundation` and `objc2-encode` are
  [currently][#23] licensed under [the MIT license][MIT].
- All other crates are trio-licensed under the [Zlib], [Apache-2.0] or [MIT]
  license, at your option.

Furthermore, the crates are (usually automatically) derived from Apple SDKs,
and that may have implications for licensing, see below for details.

[#23]: https://github.com/madsmtm/objc2/issues/23
[MIT]: https://opensource.org/license/MIT
[Zlib]: https://zlib.net/zlib_license.html
[Apache-2.0]: https://www.apache.org/licenses/LICENSE-2.0

## Apple SDKs

These crates are derived from Apple SDKs shipped with Xcode. You can obtain a
copy of the Xcode license at:

https://www.apple.com/legal/sla/docs/xcode.pdf

Or by typing `xcodebuild -license` in your terminal.

From reading the license, it is unclear whether distributing derived works
such as these crates are allowed?

But in any case, to practically use these crates, you will have to link, and
that only works when you have the correct Xcode SDK available to provide the
required `.tbd` files, which is why we choose to still use the normal SPDX
identifiers in the crates (Xcode is required to use the crates, and when using
Xcode you have already agreed to the Xcode license).
````

### Text 63: MIT License

Used by: adler2 2.0.1, ahash 0.8.12, allocator-api2 0.2.21, ambient-authority 0.0.2, anstream 1.0.0, anstyle 1.0.14, anstyle-parse 1.0.0, anstyle-query 1.1.5, anstyle-wincon 3.0.11, anyhow 1.0.104, arc-swap 1.9.5, arrayvec 0.7.8, ash 0.38.0+1.3.281, atomic-waker 1.1.2, axum 0.8.9, base62 2.2.6, bit-set 0.8.0, bit-set 0.9.1, bit-vec 0.8.0, bit-vec 0.9.1, bitflags 1.3.2, bitflags 2.13.2, block-buffer 0.10.4, block-buffer 0.12.1, brotli 7.0.0, bumpalo 3.20.4, bytes 1.12.1, cairo-rs 0.22.11, cairo-sys-rs 0.22.9, cap-primitives 4.0.3, cap-std 4.0.3, cfg-if 1.0.5, chacha20 0.10.2, colorchoice 1.0.5, const-oid 0.10.3, core-foundation 0.10.1, core-foundation 0.9.4, core-foundation-sys 0.8.7, core\_detect 1.0.0, cpufeatures 0.2.17, cpufeatures 0.3.1, crypto-common 0.1.7, crypto-common 0.2.2, data-url 0.3.2, digest 0.10.7, digest 0.11.3, dirs 6.0.0, dirs-sys 0.5.0, dlib 0.5.3, dyn-clone 1.0.20, ed25519 2.2.3, either 1.19.0, encoding\_rs 0.8.44, env\_filter 2.1.0, env\_logger 0.11.12, equivalent 1.0.3, errno 0.3.15, event-listener 5.4.2, fastrand 2.5.0, filetime 0.2.30, flate2 1.1.11, float-cmp 0.9.0, flume 0.11.1, fnv 1.0.7, form\_urlencoded 1.2.2, fs-set-times 0.20.3, futf 0.1.5, futures 0.3.34, futures-channel 0.3.34, futures-core 0.3.34, futures-executor 0.3.34, futures-intrusive 0.5.0, futures-io 0.3.34, futures-sink 0.3.34, futures-task 0.3.34, futures-util 0.3.34, gdk-pixbuf 0.22.11, gdk-pixbuf-sys 0.22.9, gdk4 0.11.5, gdk4-sys 0.11.5, getrandom 0.2.17, getrandom 0.3.4, getrandom 0.4.3, gio 0.22.11, gio-sys 0.22.11, glib 0.22.11, glib-sys 0.22.11, glow 0.17.0, gobject-sys 0.22.9, gpu-allocator 0.28.0, gpu-descriptor 0.3.2, gpu-descriptor-types 0.2.0, graphene-rs 0.22.8, graphene-sys 0.22.9, gsk4 0.11.5, gsk4-sys 0.11.5, gstreamer 0.25.4, gstreamer-app 0.25.2, gstreamer-app-sys 0.25.4, gstreamer-audio 0.25.4, gstreamer-audio-sys 0.25.4, gstreamer-base 0.25.4, gstreamer-base-sys 0.25.4, gstreamer-sys 0.25.4, gtk4 0.11.5, gtk4-sys 0.11.5, h2 0.4.20, hashbrown 0.15.5, hashbrown 0.16.1, hashbrown 0.17.1, html5ever 0.27.0, http 1.5.0, http-body 1.1.0, http-body-util 0.1.5, httparse 1.10.1, httpdate 1.0.3, hybrid-array 0.4.15, hyper 1.12.0, hyper-rustls 0.27.10, hyper-util 0.1.21, iana-time-zone 0.1.65, idna 1.1.0, idna\_adapter 1.2.2, indexmap 2.14.2, io-extras 0.19.0, io-lifetimes 2.0.4, io-lifetimes 3.0.1, ipnet 2.12.2, is\_terminal\_polyfill 1.70.2, itertools 0.15.0, itoa 1.0.19, khronos-egl 6.0.0, kstring 2.0.5, kurbo 0.13.1, lazy\_static 1.5.1, lexical-core 1.0.6, lexical-parse-float 1.0.6, lexical-parse-integer 1.0.6, lexical-util 1.0.7, lexical-write-float 1.0.6, lexical-write-integer 1.0.6, libc 0.2.191, libsqlite3-sys 0.30.1, linux-raw-sys 0.12.1, lock\_api 0.4.14, log 0.4.35, markup5ever 0.12.1, markup5ever\_rcdom 0.3.0, matchers 0.2.0, maybe-owned 0.3.4, memmap2 0.9.12, memoffset 0.9.1, mime 0.3.18, mio 1.2.5, new\_debug\_unreachable 1.0.6, num 0.4.3, num-bigint 0.4.8, num-complex 0.4.6, num-integer 0.1.47, num-iter 0.1.46, num-rational 0.4.2, num-traits 0.2.19, once\_cell 1.21.4, once\_cell\_polyfill 1.70.2, openssl-probe 0.2.2, option-operations 0.6.1, ordered-float 2.10.1, ordered-float 5.5.1, pango 0.22.9, pango-sys 0.22.11, pangocairo 0.22.9, pangocairo-sys 0.22.9, parking 2.2.1, parking\_lot 0.12.5, parking\_lot\_core 0.9.12, percent-encoding 2.3.2, pico-args 0.5.0, pin-project-lite 0.2.17, png 0.17.16, png 0.18.1, pollster 0.4.0, polycool 0.4.0, ppv-lite86 0.2.21, presser 0.3.1, process-wrap 10.0.1, quick-error 2.0.1, rand 0.10.4, rand 0.9.5, rand\_chacha 0.9.0, rand\_core 0.10.1, rand\_core 0.9.5, raw-window-metal 1.1.0, ref-cast 1.0.27, regex 1.13.1, regex-automata 0.4.18, regex-lite 0.1.9, regex-syntax 0.8.11, relative-path 2.0.3, renderdoc-sys 1.1.0, reqwest 0.13.5, resvg 0.46.0, ropey 1.6.1, rustc-hash 1.1.0, rustc-hash 2.1.3, rustix 1.1.6, rustix-linux-procfs 0.1.1, rustls 0.23.46, rustls-native-certs 0.8.5, rustls-pki-types 1.16.0, scopeguard 1.2.0, semver 1.0.28, serde 1.0.229, serde\_core 1.0.229, serde\_json 1.0.154, serde\_path\_to\_error 0.1.20, serde\_urlencoded 0.7.1, sha1 0.10.7, sha2 0.10.9, sha2 0.11.1, sharded-slab 0.1.7, signal-hook-registry 1.4.8, signature 2.2.0, siphasher 1.0.4, slab 0.4.12, smallvec 1.16.5, socket2 0.6.5, sqlx 0.8.6, sqlx-core 0.8.6, sqlx-sqlite 0.8.6, stable\_deref\_trait 1.2.1, strict-num 0.1.1, string\_cache 0.8.9, svgtypes 0.16.2, system-configuration 0.7.0, system-configuration-sys 0.6.0, tar 0.4.46, tendril 0.4.3, thiserror 1.0.69, thiserror 2.0.21, thread\_local 1.1.10, tinyvec 1.13.3, tokio-rustls 0.26.6, tokio-tungstenite 0.28.0, tower 0.5.3, tower-http 0.6.11, tower-http 0.7.1, tower-layer 0.3.3, tower-service 0.3.3, tracing 0.1.44, tracing-core 0.1.36, tracing-log 0.2.0, tracing-subscriber 0.3.23, try-lock 0.2.5, ttf-parser 0.25.1, tungstenite 0.28.0, two-face 0.4.5, typed-path 0.13.0, unicase 2.10.0, unicode-bidi 0.3.18, unicode-id 0.3.7, unicode-ident 1.0.27, unicode-normalization 0.1.26, unicode-properties 0.1.5, unicode-segmentation 1.13.3, unicode-width 0.2.3, ureq-proto 0.7.1, url 2.5.8, usvg 0.46.0, utf-8 0.7.6, utf8-zero 0.8.1, utf8\_iter 1.1.0, utf8parse 0.2.2, utf\_types 1.0.0, uuid 1.29.3, vte 0.15.0, want 0.3.2, wayland-sys 0.31.11, which 8.0.6, wuff 0.2.10, xml5ever 0.18.1, zerocopy 0.8.63, zeroize 1.9.1, zmij 1.0.23

````text
Permission is hereby granted, free of charge, to any
person obtaining a copy of this software and associated
documentation files (the "Software"), to deal in the
Software without restriction, including without
limitation the rights to use, copy, modify, merge,
publish, distribute, sublicense, and/or sell copies of
the Software, and to permit persons to whom the Software
is furnished to do so, subject to the following
conditions:

The above copyright notice and this permission notice
shall be included in all copies or substantial portions
of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF
ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED
TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A
PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT
SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY
CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION
OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR
IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
DEALINGS IN THE SOFTWARE.
````

### Text 64: MIT License

Used by: aho-corasick 1.1.5, async-compression 0.4.52, aws-lc-sys 0.47.0, base64 0.22.1, base64 0.23.1, bincode 1.3.3, bstr 1.13.1, byteorder 1.5.0, byteorder-lite 0.1.0, color\_quant 1.1.0, compression-codecs 0.4.47, compression-core 0.4.34, crossbeam-channel 0.5.17, crossbeam-queue 0.3.14, crossbeam-utils 0.8.23, csv 1.4.0, csv-core 0.1.13, data-encoding 2.11.1, fontdb 0.23.0, generic-array 0.14.7, gif 0.14.2, globset 0.4.21, jiff 1.0.2, jiff-core 1.0.1, lz4\_flex 0.11.7, memchr 2.8.3, mime\_guess 2.0.5, muldiv 1.0.1, nix 0.31.4, nix 0.32.0, nu-ansi-term 0.50.3, phf 0.11.3, phf 0.13.1, phf\_shared 0.11.3, phf\_shared 0.13.1, roxmltree 0.20.0, roxmltree 0.21.2, rquickjs-sys 0.14.0, rust-embed 8.14.0, rust-embed-utils 8.14.0, rustybuzz 0.20.1, same-file 1.0.6, security-framework 3.7.0, security-framework-sys 2.17.0, simplecss 0.2.2, spin 0.9.9, tracing-core 0.1.36, two-face 0.4.5, twox-hash 1.6.3, twox-hash 2.1.5, typenum 1.20.1, unicode-bidi-mirroring 0.4.0, unicode-ccc 0.4.0, unicode-vo 0.1.0, walkdir 2.5.0, weezl 0.1.12, winapi-util 0.1.11, xmlwriter 0.1.0, zip 9.8.1, KaTeX font metrics and symbols (in ratex-font), mhchem 3.3.0 (in ratex-parser)

````text
The MIT License (MIT)

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in
all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
THE SOFTWARE.
````

### Text 65: MIT License

Used by: AppImage runtime (type2-runtime 20251108)

````text
MIT License

Copyright (c) 2004-23 probonopd

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.

The AppImage runtime executable contains statically linked code from
the following third party libraries, which are licensed under
the following terms:

* musl libc, licensed under the terms of
  https://git.musl-libc.org/cgit/musl/tree/COPYRIGHT
* libfuse, licensed under the terms of
  https://github.com/libfuse/libfuse/blob/master/LGPL2.txt
* squashfuse, licensed under the terms of
  https://github.com/vasi/squashfuse/blob/master/LICENSE
* libzstd, licensed under the terms of
  https://github.com/facebook/zstd/blob/dev/LICENSE
* zlib, licensed under the terms of
  https://zlib.net/zlib_license.html
````

### Text 66: MIT License

Used by: atoi 2.0.0, atomic\_refcell 0.1.14, axum-core 0.5.6, block2 0.6.2, core\_maths 0.1.1, crc 3.4.0, crc-catalog 2.5.0, crc32fast 1.5.5, dispatch2 0.3.1, fdeflate 0.3.7, field-offset 0.3.6, fontconfig-parser 0.5.8, half 2.7.1, image 0.25.10, image-webp 0.2.4, imagesize 0.14.0, imagesize 0.15.0, mac 0.1.1, matchit 0.8.4, miniz\_oxide 0.8.9, miniz\_oxide 0.9.1, multer 3.1.0, naga 29.0.4, nsh-platform-web 0.6.1, objc2 0.6.5, objc2-app-kit 0.3.2, objc2-core-foundation 0.3.2, objc2-core-graphics 0.3.2, objc2-core-text 0.3.2, objc2-encode 4.1.0, objc2-foundation 0.3.2, objc2-image-io 0.3.2, objc2-io-kit 0.3.2, objc2-io-surface 0.3.2, objc2-metal 0.3.2, objc2-quartz-core 0.3.2, precomputed-hash 0.1.1, profiling 1.0.18, range-alloc 0.1.5, raw-window-handle 0.6.2, rgb 0.8.53, rquickjs 0.14.0, rquickjs-core 0.14.0, rquickjs-sys 0.14.0, rust-i18n 4.2.4, rust-i18n-support 4.2.4, rustls-platform-verifier 0.7.1, schemars 1.2.3, simd-adler32 0.3.10, simdutf8 0.1.5, sse-stream 0.2.6, static\_assertions 1.1.0, str\_indices 0.4.4, syntect 5.3.0, taffy 0.15.1, tokio 1.54.1, tokio-stream 0.1.19, tokio-util 0.7.20, triomphe 0.1.17, two-face 0.4.5, unicode-script 0.5.9, ureq 3.5.2, wgpu 29.0.4, wgpu-core 29.0.4, wgpu-core-deps-apple 29.0.4, wgpu-core-deps-windows-linux-android 29.0.4, wgpu-hal 29.0.4, wgpu-naga-bridge 29.0.4, wgpu-types 29.0.4, zune-core 0.5.3, zune-jpeg 0.5.15, Rust standard library, acorn 8.19.0 (JavaScript), mimalloc 2.1.7 (in the AppImage runtime)

````text
MIT License

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
````

### Text 67: MIT License

Used by: atomic-waker 1.1.2

````text
===============================================================================

Copyright (c) 2016 Alex Crichton
Copyright (c) 2017 The Tokio Authors

Licensed under the Apache License, Version 2.0 (the "License");
you may not use this file except in compliance with the License.
You may obtain a copy of the License at

	http://www.apache.org/licenses/LICENSE-2.0

Unless required by applicable law or agreed to in writing, software
distributed under the License is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the License for the specific language governing permissions and
limitations under the License.

===============================================================================

Copyright (c) 2016 Alex Crichton
Copyright (c) 2017 The Tokio Authors

Permission is hereby granted, free of charge, to any
person obtaining a copy of this software and associated
documentation files (the "Software"), to deal in the
Software without restriction, including without
limitation the rights to use, copy, modify, merge,
publish, distribute, sublicense, and/or sell copies of
the Software, and to permit persons to whom the Software
is furnished to do so, subject to the following
conditions:

The above copyright notice and this permission notice
shall be included in all copies or substantial portions
of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF
ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED
TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A
PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT
SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY
CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION
OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR
IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
DEALINGS IN THE SOFTWARE.
````

### Text 68: MIT License

Used by: bytemuck 1.25.2

````text
MIT License

Copyright (c) 2019 Daniel "Lokathor" Gee.

Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the "Software"), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice (including the next paragraph) shall be included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
````

### Text 69: MIT License

Used by: Cloudflare Code Mode 0.5.6 (JavaScript, modified)

````text
MIT License Copyright (c) 2025 Cloudflare, Inc.

Permission is hereby granted, free of
charge, to any person obtaining a copy of this software and associated
documentation files (the "Software"), to deal in the Software without
restriction, including without limitation the rights to use, copy, modify, merge,
publish, distribute, sublicense, and/or sell copies of the Software, and to
permit persons to whom the Software is furnished to do so, subject to the
following conditions:

The above copyright notice and this permission notice
(including the next paragraph) shall be included in all copies or substantial
portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF
ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO
EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR
OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
THE SOFTWARE.
````

### Text 70: MIT License

Used by: fancy-regex 0.16.2, fancy-regex 0.20.2, two-face 0.4.5

````text
The MIT License

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in
all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
THE SOFTWARE.
````

### Text 71: MIT License

Used by: hashlink 0.10.0

````text
This work is derived in part from the `linked-hash-map` crate, Copyright (c)
2015 The Rust Project Developers

Permission is hereby granted, free of charge, to any
person obtaining a copy of this software and associated
documentation files (the "Software"), to deal in the
Software without restriction, including without
limitation the rights to use, copy, modify, merge,
publish, distribute, sublicense, and/or sell copies of
the Software, and to permit persons to whom the Software
is furnished to do so, subject to the following
conditions:

The above copyright notice and this permission notice
shall be included in all copies or substantial portions
of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF
ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED
TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A
PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT
SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY
CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION
OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR
IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
DEALINGS IN THE SOFTWARE.
````

### Text 72: MIT License

Used by: integer-encoding 3.0.4

````text
The MIT License (MIT)

Copyright (c) 2016 Google Inc. (lewinb@google.com) -- though not an official
Google product or in any way related!
Copyright (c) 2018-2020 Lewin Bormann (lbo@spheniscida.de)

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to
deal in the Software without restriction, including without limitation the
rights to use, copy, modify, merge, publish, distribute, sublicense, and/or
sell copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in
all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS
IN THE SOFTWARE.
````

### Text 73: MIT License

Used by: markdown 1.0.0

````text
(The MIT License)

Copyright (c) 2022 Titus Wormer <tituswormer@gmail.com>

Permission is hereby granted, free of charge, to any person obtaining
a copy of this software and associated documentation files (the
'Software'), to deal in the Software without restriction, including
without limitation the rights to use, copy, modify, merge, publish,
distribute, sublicense, and/or sell copies of the Software, and to
permit persons to whom the Software is furnished to do so, subject to
the following conditions:

The above copyright notice and this permission notice shall be
included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED 'AS IS', WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.
IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY
CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT,
TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE
SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
````

### Text 74: MIT License

Used by: musl libc 1.2.5 (in the AppImage runtime)

````text
musl as a whole is licensed under the following standard MIT license:

----------------------------------------------------------------------
Copyright © 2005-2020 Rich Felker, et al.

Permission is hereby granted, free of charge, to any person obtaining
a copy of this software and associated documentation files (the
"Software"), to deal in the Software without restriction, including
without limitation the rights to use, copy, modify, merge, publish,
distribute, sublicense, and/or sell copies of the Software, and to
permit persons to whom the Software is furnished to do so, subject to
the following conditions:

The above copyright notice and this permission notice shall be
included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.
IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY
CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT,
TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE
SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
----------------------------------------------------------------------

Authors/contributors include:

A. Wilcox
Ada Worcester
Alex Dowad
Alex Suykov
Alexander Monakov
Andre McCurdy
Andrew Kelley
Anthony G. Basile
Aric Belsito
Arvid Picciani
Bartosz Brachaczek
Benjamin Peterson
Bobby Bingham
Boris Brezillon
Brent Cook
Chris Spiegel
Clément Vasseur
Daniel Micay
Daniel Sabogal
Daurnimator
David Carlier
David Edelsohn
Denys Vlasenko
Dmitry Ivanov
Dmitry V. Levin
Drew DeVault
Emil Renner Berthing
Fangrui Song
Felix Fietkau
Felix Janda
Gianluca Anzolin
Hauke Mehrtens
He X
Hiltjo Posthuma
Isaac Dunham
Jaydeep Patil
Jens Gustedt
Jeremy Huntwork
Jo-Philipp Wich
Joakim Sindholt
John Spencer
Julien Ramseier
Justin Cormack
Kaarle Ritvanen
Khem Raj
Kylie McClain
Leah Neukirchen
Luca Barbato
Luka Perkov
M Farkas-Dyck (Strake)
Mahesh Bodapati
Markus Wichmann
Masanori Ogino
Michael Clark
Michael Forney
Mikhail Kremnyov
Natanael Copa
Nicholas J. Kain
orc
Pascal Cuoq
Patrick Oppenlander
Petr Hosek
Petr Skocik
Pierre Carrier
Reini Urban
Rich Felker
Richard Pennington
Ryan Fairfax
Samuel Holland
Segev Finer
Shiz
sin
Solar Designer
Stefan Kristiansson
Stefan O'Rear
Szabolcs Nagy
Timo Teräs
Trutz Behn
Valentin Ochs
Will Dietz
William Haddon
William Pitcock

Portions of this software are derived from third-party works licensed
under terms compatible with the above MIT license:

The TRE regular expression implementation (src/regex/reg* and
src/regex/tre*) is Copyright © 2001-2008 Ville Laurikari and licensed
under a 2-clause BSD license (license text in the source files). The
included version has been heavily modified by Rich Felker in 2012, in
the interests of size, simplicity, and namespace cleanliness.

Much of the math library code (src/math/* and src/complex/*) is
Copyright © 1993,2004 Sun Microsystems or
Copyright © 2003-2011 David Schultz or
Copyright © 2003-2009 Steven G. Kargl or
Copyright © 2003-2009 Bruce D. Evans or
Copyright © 2008 Stephen L. Moshier or
Copyright © 2017-2018 Arm Limited
and labelled as such in comments in the individual source files. All
have been licensed under extremely permissive terms.

The ARM memcpy code (src/string/arm/memcpy.S) is Copyright © 2008
The Android Open Source Project and is licensed under a two-clause BSD
license. It was taken from Bionic libc, used on Android.

The AArch64 memcpy and memset code (src/string/aarch64/*) are
Copyright © 1999-2019, Arm Limited.

The implementation of DES for crypt (src/crypt/crypt_des.c) is
Copyright © 1994 David Burren. It is licensed under a BSD license.

The implementation of blowfish crypt (src/crypt/crypt_blowfish.c) was
originally written by Solar Designer and placed into the public
domain. The code also comes with a fallback permissive license for use
in jurisdictions that may not recognize the public domain.

The smoothsort implementation (src/stdlib/qsort.c) is Copyright © 2011
Valentin Ochs and is licensed under an MIT-style license.

The x86_64 port was written by Nicholas J. Kain and is licensed under
the standard MIT terms.

The mips and microblaze ports were originally written by Richard
Pennington for use in the ellcc project. The original code was adapted
by Rich Felker for build system and code conventions during upstream
integration. It is licensed under the standard MIT terms.

The mips64 port was contributed by Imagination Technologies and is
licensed under the standard MIT terms.

The powerpc port was also originally written by Richard Pennington,
and later supplemented and integrated by John Spencer. It is licensed
under the standard MIT terms.

All other files which have no copyright comments are original works
produced specifically for use as part of this library, written either
by Rich Felker, the main author of the library, or by one or more
contibutors listed above. Details on authorship of individual files
can be found in the git version control history of the project. The
omission of copyright and license comments in each file is in the
interest of source tree size.

In addition, permission is hereby granted for all public header files
(include/* and arch/*/bits/*) and crt files intended to be linked into
applications (crt/*, ldso/dlstart.c, and arch/*/crt_arch.h) to omit
the copyright notice and permission notice otherwise required by the
license, and to use these files without any requirement of
attribution. These files include substantial contributions from:

Bobby Bingham
John Spencer
Nicholas J. Kain
Rich Felker
Richard Pennington
Stefan Kristiansson
Szabolcs Nagy

all of whom have explicitly granted such permission.

This file previously contained text expressing a belief that most of
the files covered by the above exception were sufficiently trivial not
to be subject to copyright, resulting in confusion over whether it
negated the permissions granted in the license. In the spirit of
permissive licensing, and of not having licensing issues being an
obstacle to adoption, that text has been removed.
````

### Text 75: MIT License

Used by: onig 6.5.3

````text
# Rust-Onig is Open Source!

All source code in this repository is distributed under the terms of
the *MIT License* unless otherwise stated. The Oniguruma source code
remains the property of the original authors and is re-distributed
under the original license.

> The MIT License (MIT)
>
> Copyright (c) 2015 Will Speak <will@willspeak.me>, Ivan Ivashchenko
> <defuz@me.com>, and contributors.
>
> Permission is hereby granted, free of charge, to any person obtaining a copy
> of this software and associated documentation files (the "Software"), to deal
> in the Software without restriction, including without limitation the rights
> to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
> copies of the Software, and to permit persons to whom the Software is
> furnished to do so, subject to the following conditions:
>
> The above copyright notice and this permission notice shall be included in all
> copies or substantial portions of the Software.
>
> THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
> IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
> FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
> AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
> LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
> OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
> SOFTWARE.
````

### Text 76: MIT License

Used by: onig\_sys 69.9.3

````text
# Rust-Onig is Open Source!

All source code in this repository is distributed under the terms of
the *MIT License* unless otherwise stated. The Oniguruma source code
remains the property of the original authors and is re-distributed
under the original license, see [COPYING](oniguruma/COPYING) for more
information.

> The MIT License (MIT)
>
> Copyright (c) 2015 Will Speak <will@willspeak.me>, Ivan Ivashchenko
> <defuz@me.com>, and contributors.
>
> Permission is hereby granted, free of charge, to any person obtaining a copy
> of this software and associated documentation files (the "Software"), to deal
> in the Software without restriction, including without limitation the rights
> to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
> copies of the Software, and to permit persons to whom the Software is
> furnished to do so, subject to the following conditions:
>
> The above copyright notice and this permission notice shall be included in all
> copies or substantial portions of the Software.
>
> THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
> IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
> FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
> AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
> LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
> OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
> SOFTWARE.
````

### Text 77: MIT License

Used by: ratex-font 0.1.16, ratex-layout 0.1.16, ratex-lexer 0.1.16, ratex-parser 0.1.16, ratex-types 0.1.16

````text
MIT License

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.

---

Third-party fonts bundled in this repository (KaTeX_* .ttf / .woff / .woff2)
are not under the MIT License above. They are licensed under the SIL Open Font
License, Version 1.1. See THIRD_PARTY_NOTICES.txt and the licenses/ directory.
````

### Text 78: MIT License

Used by: ring 0.17.14

````text
Permission is hereby granted, free of charge, to any
person obtaining a copy of this software and associated
documentation files (the "Software"), to deal in the
Software without restriction, including without
limitation the rights to use, copy, modify, merge,
publish, distribute, sublicense, and/or sell copies of
the Software, and to permit persons to whom the Software
is furnished to do so, subject to the following
conditions:

The above copyright notice and this permission notice
shall be included in all copies or substantial portions
of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF
ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED
TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A
PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT
SHALL THE AUTHOR OR COPYRIGHT HOLDERS BE LIABLE FOR ANY
CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION
OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR
IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
DEALINGS IN THE SOFTWARE.
````

### Text 79: MIT License

Used by: rustybuzz 0.20.1, windows 0.62.2, windows-collections 0.3.2, windows-core 0.62.2, windows-future 0.3.2, windows-link 0.2.1, windows-numerics 0.3.1, windows-registry 0.6.1, windows-result 0.4.1, windows-strings 0.5.1, windows-sys 0.52.0, windows-sys 0.61.2, windows-targets 0.52.6, windows-threading 0.2.1, windows\_x86\_64\_msvc 0.52.6

````text
    MIT License

    Permission is hereby granted, free of charge, to any person obtaining a copy
    of this software and associated documentation files (the "Software"), to deal
    in the Software without restriction, including without limitation the rights
    to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
    copies of the Software, and to permit persons to whom the Software is
    furnished to do so, subject to the following conditions:

    The above copyright notice and this permission notice shall be included in all
    copies or substantial portions of the Software.

    THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
    IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
    FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
    AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
    LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
    OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
    SOFTWARE
````

### Text 80: MIT License

Used by: two-face 0.4.5

````text
MIT License

Copyright (c) 2016-2021 Viktor Qvarfordt and other contributors
https://github.com/JuliaLang/julia-sublime/contributors

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
````

### Text 81: MIT License

Used by: two-face 0.4.5

````text
## License:
Copyright (c) 2012 Anton S. Gnidenko (aka tosher)

Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated
documentation files (the "Software"), to deal in the Software without restriction, including without limitation
the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software,
and to permit persons to whom the Software is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or substantial
portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED
TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL
THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF
CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
DEALINGS IN THE SOFTWARE.

## External licenses
This project uses code from other open source projects which may include licenses of their own.
````

### Text 82: MIT License

Used by: two-face 0.4.5

````text
The MIT License (MIT)
=====================

The MIT License (MIT)

Copyright (c) 2014 Brandon Wamboldt

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in
all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
THE SOFTWARE.
````

### Text 83: MIT License

Used by: two-face 0.4.5

````text
Copyright (c) Microsoft Corporation

All rights reserved.

MIT License

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
````

### Text 84: MIT License

Used by: two-face 0.4.5

````text
Stylus Package for Sublime Text
Copyright (c) 2011-2013 Billy Moon <billy@itaccess.org>

Includes Stylus Language Definition for Sublime Text
Copyright (c) 2013 Dmitriy Kubyshkin <dmitriy@kubyshkin.ru>

Permission is hereby granted, free of charge, to any person
obtaining a copy of this software and associated documentation
files (the "Software"), to deal in the Software without
restriction, including without limitation the rights to use,
copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the
Software is furnished to do so, subject to the following
conditions:

The above copyright notice and this permission notice shall be
included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES
OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT
HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR
OTHER DEALINGS IN THE SOFTWARE.
````

### Text 85: MIT License

Used by: two-face 0.4.5

````text
The MIT License (Expat)

Copyright (c) 2018 Jeff Fowler

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in
all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
THE SOFTWARE.
````

### Text 86: MIT License

Used by: two-face 0.4.5

````text
MIT License (MIT)
=====================

The MIT License (MIT)

Copyright (c) 2015 Brandon Wamboldt

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in
all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
THE SOFTWARE.
````

### Text 87: MIT No Attribution

Used by: constant\_time\_eq 0.6.1

````text
Permission is hereby granted, free of charge, to any person obtaining a
copy of this software and associated documentation files (the
"Software"), to deal in the Software without restriction, including
without limitation the rights to use, copy, modify, merge, publish,
distribute, sublicense, and/or sell copies of the Software, and to
permit persons to whom the Software is furnished to do so.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS
OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.
IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY
CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT,
TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE
SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
````

### Text 88: Mozilla Public License 2.0

Used by: option-ext 0.2.0

````text
Mozilla Public License Version 2.0
==================================

1. Definitions
--------------

1.1. "Contributor"
    means each individual or legal entity that creates, contributes to
    the creation of, or owns Covered Software.

1.2. "Contributor Version"
    means the combination of the Contributions of others (if any) used
    by a Contributor and that particular Contributor's Contribution.

1.3. "Contribution"
    means Covered Software of a particular Contributor.

1.4. "Covered Software"
    means Source Code Form to which the initial Contributor has attached
    the notice in Exhibit A, the Executable Form of such Source Code
    Form, and Modifications of such Source Code Form, in each case
    including portions thereof.

1.5. "Incompatible With Secondary Licenses"
    means

    (a) that the initial Contributor has attached the notice described
        in Exhibit B to the Covered Software; or

    (b) that the Covered Software was made available under the terms of
        version 1.1 or earlier of the License, but not also under the
        terms of a Secondary License.

1.6. "Executable Form"
    means any form of the work other than Source Code Form.

1.7. "Larger Work"
    means a work that combines Covered Software with other material, in
    a separate file or files, that is not Covered Software.

1.8. "License"
    means this document.

1.9. "Licensable"
    means having the right to grant, to the maximum extent possible,
    whether at the time of the initial grant or subsequently, any and
    all of the rights conveyed by this License.

1.10. "Modifications"
    means any of the following:

    (a) any file in Source Code Form that results from an addition to,
        deletion from, or modification of the contents of Covered
        Software; or

    (b) any new file in Source Code Form that contains any Covered
        Software.

1.11. "Patent Claims" of a Contributor
    means any patent claim(s), including without limitation, method,
    process, and apparatus claims, in any patent Licensable by such
    Contributor that would be infringed, but for the grant of the
    License, by the making, using, selling, offering for sale, having
    made, import, or transfer of either its Contributions or its
    Contributor Version.

1.12. "Secondary License"
    means either the GNU General Public License, Version 2.0, the GNU
    Lesser General Public License, Version 2.1, the GNU Affero General
    Public License, Version 3.0, or any later versions of those
    licenses.

1.13. "Source Code Form"
    means the form of the work preferred for making modifications.

1.14. "You" (or "Your")
    means an individual or a legal entity exercising rights under this
    License. For legal entities, "You" includes any entity that
    controls, is controlled by, or is under common control with You. For
    purposes of this definition, "control" means (a) the power, direct
    or indirect, to cause the direction or management of such entity,
    whether by contract or otherwise, or (b) ownership of more than
    fifty percent (50%) of the outstanding shares or beneficial
    ownership of such entity.

2. License Grants and Conditions
--------------------------------

2.1. Grants

Each Contributor hereby grants You a world-wide, royalty-free,
non-exclusive license:

(a) under intellectual property rights (other than patent or trademark)
    Licensable by such Contributor to use, reproduce, make available,
    modify, display, perform, distribute, and otherwise exploit its
    Contributions, either on an unmodified basis, with Modifications, or
    as part of a Larger Work; and

(b) under Patent Claims of such Contributor to make, use, sell, offer
    for sale, have made, import, and otherwise transfer either its
    Contributions or its Contributor Version.

2.2. Effective Date

The licenses granted in Section 2.1 with respect to any Contribution
become effective for each Contribution on the date the Contributor first
distributes such Contribution.

2.3. Limitations on Grant Scope

The licenses granted in this Section 2 are the only rights granted under
this License. No additional rights or licenses will be implied from the
distribution or licensing of Covered Software under this License.
Notwithstanding Section 2.1(b) above, no patent license is granted by a
Contributor:

(a) for any code that a Contributor has removed from Covered Software;
    or

(b) for infringements caused by: (i) Your and any other third party's
    modifications of Covered Software, or (ii) the combination of its
    Contributions with other software (except as part of its Contributor
    Version); or

(c) under Patent Claims infringed by Covered Software in the absence of
    its Contributions.

This License does not grant any rights in the trademarks, service marks,
or logos of any Contributor (except as may be necessary to comply with
the notice requirements in Section 3.4).

2.4. Subsequent Licenses

No Contributor makes additional grants as a result of Your choice to
distribute the Covered Software under a subsequent version of this
License (see Section 10.2) or under the terms of a Secondary License (if
permitted under the terms of Section 3.3).

2.5. Representation

Each Contributor represents that the Contributor believes its
Contributions are its original creation(s) or it has sufficient rights
to grant the rights to its Contributions conveyed by this License.

2.6. Fair Use

This License is not intended to limit any rights You have under
applicable copyright doctrines of fair use, fair dealing, or other
equivalents.

2.7. Conditions

Sections 3.1, 3.2, 3.3, and 3.4 are conditions of the licenses granted
in Section 2.1.

3. Responsibilities
-------------------

3.1. Distribution of Source Form

All distribution of Covered Software in Source Code Form, including any
Modifications that You create or to which You contribute, must be under
the terms of this License. You must inform recipients that the Source
Code Form of the Covered Software is governed by the terms of this
License, and how they can obtain a copy of this License. You may not
attempt to alter or restrict the recipients' rights in the Source Code
Form.

3.2. Distribution of Executable Form

If You distribute Covered Software in Executable Form then:

(a) such Covered Software must also be made available in Source Code
    Form, as described in Section 3.1, and You must inform recipients of
    the Executable Form how they can obtain a copy of such Source Code
    Form by reasonable means in a timely manner, at a charge no more
    than the cost of distribution to the recipient; and

(b) You may distribute such Executable Form under the terms of this
    License, or sublicense it under different terms, provided that the
    license for the Executable Form does not attempt to limit or alter
    the recipients' rights in the Source Code Form under this License.

3.3. Distribution of a Larger Work

You may create and distribute a Larger Work under terms of Your choice,
provided that You also comply with the requirements of this License for
the Covered Software. If the Larger Work is a combination of Covered
Software with a work governed by one or more Secondary Licenses, and the
Covered Software is not Incompatible With Secondary Licenses, this
License permits You to additionally distribute such Covered Software
under the terms of such Secondary License(s), so that the recipient of
the Larger Work may, at their option, further distribute the Covered
Software under the terms of either this License or such Secondary
License(s).

3.4. Notices

You may not remove or alter the substance of any license notices
(including copyright notices, patent notices, disclaimers of warranty,
or limitations of liability) contained within the Source Code Form of
the Covered Software, except that You may alter any license notices to
the extent required to remedy known factual inaccuracies.

3.5. Application of Additional Terms

You may choose to offer, and to charge a fee for, warranty, support,
indemnity or liability obligations to one or more recipients of Covered
Software. However, You may do so only on Your own behalf, and not on
behalf of any Contributor. You must make it absolutely clear that any
such warranty, support, indemnity, or liability obligation is offered by
You alone, and You hereby agree to indemnify every Contributor for any
liability incurred by such Contributor as a result of warranty, support,
indemnity or liability terms You offer. You may include additional
disclaimers of warranty and limitations of liability specific to any
jurisdiction.

4. Inability to Comply Due to Statute or Regulation
---------------------------------------------------

If it is impossible for You to comply with any of the terms of this
License with respect to some or all of the Covered Software due to
statute, judicial order, or regulation then You must: (a) comply with
the terms of this License to the maximum extent possible; and (b)
describe the limitations and the code they affect. Such description must
be placed in a text file included with all distributions of the Covered
Software under this License. Except to the extent prohibited by statute
or regulation, such description must be sufficiently detailed for a
recipient of ordinary skill to be able to understand it.

5. Termination
--------------

5.1. The rights granted under this License will terminate automatically
if You fail to comply with any of its terms. However, if You become
compliant, then the rights granted under this License from a particular
Contributor are reinstated (a) provisionally, unless and until such
Contributor explicitly and finally terminates Your grants, and (b) on an
ongoing basis, if such Contributor fails to notify You of the
non-compliance by some reasonable means prior to 60 days after You have
come back into compliance. Moreover, Your grants from a particular
Contributor are reinstated on an ongoing basis if such Contributor
notifies You of the non-compliance by some reasonable means, this is the
first time You have received notice of non-compliance with this License
from such Contributor, and You become compliant prior to 30 days after
Your receipt of the notice.

5.2. If You initiate litigation against any entity by asserting a patent
infringement claim (excluding declaratory judgment actions,
counter-claims, and cross-claims) alleging that a Contributor Version
directly or indirectly infringes any patent, then the rights granted to
You by any and all Contributors for the Covered Software under Section
2.1 of this License shall terminate.

5.3. In the event of termination under Sections 5.1 or 5.2 above, all
end user license agreements (excluding distributors and resellers) which
have been validly granted by You or Your distributors under this License
prior to termination shall survive termination.

************************************************************************
*                                                                      *
*  6. Disclaimer of Warranty                                           *
*  -------------------------                                           *
*                                                                      *
*  Covered Software is provided under this License on an "as is"       *
*  basis, without warranty of any kind, either expressed, implied, or  *
*  statutory, including, without limitation, warranties that the       *
*  Covered Software is free of defects, merchantable, fit for a        *
*  particular purpose or non-infringing. The entire risk as to the     *
*  quality and performance of the Covered Software is with You.        *
*  Should any Covered Software prove defective in any respect, You     *
*  (not any Contributor) assume the cost of any necessary servicing,   *
*  repair, or correction. This disclaimer of warranty constitutes an   *
*  essential part of this License. No use of any Covered Software is   *
*  authorized under this License except under this disclaimer.         *
*                                                                      *
************************************************************************

************************************************************************
*                                                                      *
*  7. Limitation of Liability                                          *
*  --------------------------                                          *
*                                                                      *
*  Under no circumstances and under no legal theory, whether tort      *
*  (including negligence), contract, or otherwise, shall any           *
*  Contributor, or anyone who distributes Covered Software as          *
*  permitted above, be liable to You for any direct, indirect,         *
*  special, incidental, or consequential damages of any character      *
*  including, without limitation, damages for lost profits, loss of    *
*  goodwill, work stoppage, computer failure or malfunction, or any    *
*  and all other commercial damages or losses, even if such party      *
*  shall have been informed of the possibility of such damages. This   *
*  limitation of liability shall not apply to liability for death or   *
*  personal injury resulting from such party's negligence to the       *
*  extent applicable law prohibits such limitation. Some               *
*  jurisdictions do not allow the exclusion or limitation of           *
*  incidental or consequential damages, so this exclusion and          *
*  limitation may not apply to You.                                    *
*                                                                      *
************************************************************************

8. Litigation
-------------

Any litigation relating to this License may be brought only in the
courts of a jurisdiction where the defendant maintains its principal
place of business and such litigation shall be governed by laws of that
jurisdiction, without reference to its conflict-of-law provisions.
Nothing in this Section shall prevent a party's ability to bring
cross-claims or counter-claims.

9. Miscellaneous
----------------

This License represents the complete agreement concerning the subject
matter hereof. If any provision of this License is held to be
unenforceable, such provision shall be reformed only to the extent
necessary to make it enforceable. Any law or regulation which provides
that the language of a contract shall be construed against the drafter
shall not be used to construe this License against a Contributor.

10. Versions of the License
---------------------------

10.1. New Versions

Mozilla Foundation is the license steward. Except as provided in Section
10.3, no one other than the license steward has the right to modify or
publish new versions of this License. Each version will be given a
distinguishing version number.

10.2. Effect of New Versions

You may distribute the Covered Software under the terms of the version
of the License under which You originally received the Covered Software,
or under the terms of any subsequent version published by the license
steward.

10.3. Modified Versions

If you create software not governed by this License, and you want to
create a new license for such software, you may create and use a
modified version of this License if you rename the license and remove
any references to the name of the license steward (except to note that
such modified license differs from this License).

10.4. Distributing Source Code Form that is Incompatible With Secondary
Licenses

If You choose to distribute Source Code Form that is Incompatible With
Secondary Licenses under the terms of this version of the License, the
notice described in Exhibit B of this License must be attached.

Exhibit A - Source Code Form License Notice
-------------------------------------------

  This Source Code Form is subject to the terms of the Mozilla Public
  License, v. 2.0. If a copy of the MPL was not distributed with this
  file, You can obtain one at https://mozilla.org/MPL/2.0/.

If it is not possible or desirable to put the notice in a particular
file, then You may include the notice in a location (such as a LICENSE
file in a relevant directory) where a recipient would be likely to look
for such a notice.

You may add additional accurate notices of copyright ownership.

Exhibit B - "Incompatible With Secondary Licenses" Notice
---------------------------------------------------------

  This Source Code Form is "Incompatible With Secondary Licenses", as
  defined by the Mozilla Public License, v. 2.0.
````

### Text 89: NOTICE of Rust standard library

Used by: Rust standard library

````text
Copyright notices for the Rust Standard Library

Every Rust program contains parts of the Rust Standard Library (std, core, alloc) and of the crates
it is built from. This is the notice of the Rust 1.100.0 distribution for them
(share/doc/rust/COPYRIGHT-library.html of the toolchain, and library/Cargo.lock of
github.com/rust-lang/rust at tag 1.100.0), shortened to the parts compiled into programs for
Linux, macOS, Windows and WebAssembly (wasm32-unknown-unknown).

Copyrights in the Rust Standard Library are retained by their contributors. No copyright
assignment is required to contribute to the Rust project. Some files include explicit copyright
notices and/or license notices. For full authorship information, see the version control history
or https://thanks.rust-lang.org.

Except as otherwise noted (below and/or in individual files), the Rust Standard Library is
licensed under the Apache License, Version 2.0 or the MIT license, at your option.

In-tree files

- The library: Apache-2.0 OR MIT.
  Copyright: The Rust Project Developers (see https://thanks.rust-lang.org)
- library/core/src/unicode: Unicode-3.0.
  Copyright: 1991-2024 Unicode, Inc
- Files the distribution's notice lists without a path (code from LLVM): Apache-2.0 WITH
  LLVM-exception AND (Apache-2.0 OR MIT).
  Copyright: 2003-2019 University of Illinois at Urbana-Champaign
  Copyright: The Rust Project Developers (see https://thanks.rust-lang.org)
- library/backtrace: Apache-2.0 OR MIT.
  Copyright: 2014 Alex Crichton
  Copyright: The Rust Project Developers (see https://thanks.rust-lang.org)
- library/std/src/sync/mpmc: Apache-2.0 OR MIT.
  Copyright: 2019 The Crossbeam Project Developers
  Copyright: The Rust Project Developers (see https://thanks.rust-lang.org)

Crates from crates.io that the standard library links (Rust 1.100.0)

| Crate | Version | License | Copyright (from its license file) |
| --- | --- | --- | --- |
| addr2line | 0.27.1 | Apache-2.0 OR MIT | Copyright (c) 2016-2018 The gimli Developers |
| adler2 | 2.0.1 | 0BSD OR MIT OR Apache-2.0 | Copyright (C) Jonas Schievink <jonasschievink@gmail.com> |
| cfg-if | 1.0.4 | MIT OR Apache-2.0 | Copyright (c) 2014 Alex Crichton |
| dlmalloc (WebAssembly only) | 0.2.14 | MIT OR Apache-2.0 | Copyright (c) 2014 Alex Crichton |
| gimli | 0.34.0 | MIT OR Apache-2.0 | Copyright (c) 2015 The Rust Project Developers |
| hashbrown | 0.17.1 | MIT OR Apache-2.0 | Copyright (c) 2016 Amanieu d'Antras |
| libc | 0.2.189 | MIT OR Apache-2.0 | Copyright (c) The Rust Project Developers |
| memchr | 2.8.3 | Unlicense OR MIT | Copyright (c) 2015 Andrew Gallant |
| miniz_oxide | 0.9.1 | MIT OR Zlib OR Apache-2.0 | Copyright 2013-2014 RAD Game Tools and Valve Software; Copyright 2010-2014 Rich Geldreich and Tenacious Software LLC; Copyright (c) 2017 Frommi; Copyright (c) 2017-2024 oyvindln |
| object | 0.39.1 | Apache-2.0 OR MIT | Copyright (c) 2015 The Gimli Developers |
| rustc-demangle | 0.1.28 | MIT OR Apache-2.0 | Copyright (c) 2014 Alex Crichton |

They are used here under the MIT license (memchr, miniz_oxide too); the MIT License and the
Apache License 2.0 texts are printed with this notice.
````

### Text 90: NOTICE of arrow-array

Used by: arrow-array 54.3.1, arrow-buffer 54.3.1, arrow-cast 54.3.1, arrow-data 54.3.1, arrow-ipc 54.3.1, arrow-json 54.3.1, arrow-schema 54.3.1, arrow-select 54.3.1, parquet 54.3.1

````text
Apache Arrow
Copyright 2016-2019 The Apache Software Foundation

This product includes software developed at
The Apache Software Foundation (http://www.apache.org/).

This product includes software from the SFrame project (BSD, 3-clause).
* Copyright (C) 2015 Dato, Inc.
* Copyright (c) 2009 Carnegie Mellon University.

This product includes software from the Feather project (Apache 2.0)
https://github.com/wesm/feather

This product includes software from the DyND project (BSD 2-clause)
https://github.com/libdynd

This product includes software from the LLVM project
 * distributed under the University of Illinois Open Source

This product includes software from the google-lint project
 * Copyright (c) 2009 Google Inc. All rights reserved.

This product includes software from the mman-win32 project
 * Copyright https://code.google.com/p/mman-win32/
 * Licensed under the MIT License;

This product includes software from the LevelDB project
 * Copyright (c) 2011 The LevelDB Authors. All rights reserved.
 * Use of this source code is governed by a BSD-style license that can be
 * Moved from Kudu http://github.com/cloudera/kudu

This product includes software from the CMake project
 * Copyright 2001-2009 Kitware, Inc.
 * Copyright 2012-2014 Continuum Analytics, Inc.
 * All rights reserved.

This product includes software from https://github.com/matthew-brett/multibuild (BSD 2-clause)
 * Copyright (c) 2013-2016, Matt Terry and Matthew Brett; all rights reserved.

This product includes software from the Ibis project (Apache 2.0)
 * Copyright (c) 2015 Cloudera, Inc.
 * https://github.com/cloudera/ibis

This product includes software from Dremio (Apache 2.0)
  * Copyright (C) 2017-2018 Dremio Corporation
  * https://github.com/dremio/dremio-oss

This product includes software from Google Guava (Apache 2.0)
  * Copyright (C) 2007 The Guava Authors
  * https://github.com/google/guava

This product include software from CMake (BSD 3-Clause)
  * CMake - Cross Platform Makefile Generator
  * Copyright 2000-2019 Kitware, Inc. and Contributors

The web site includes files generated by Jekyll.

--------------------------------------------------------------------------------

This product includes code from Apache Kudu, which includes the following in
its NOTICE file:

  Apache Kudu
  Copyright 2016 The Apache Software Foundation

  This product includes software developed at
  The Apache Software Foundation (http://www.apache.org/).

  Portions of this software were developed at
  Cloudera, Inc (http://www.cloudera.com/).

--------------------------------------------------------------------------------

This product includes code from Apache ORC, which includes the following in
its NOTICE file:

  Apache ORC
  Copyright 2013-2019 The Apache Software Foundation

  This product includes software developed by The Apache Software
  Foundation (http://www.apache.org/).

  This product includes software developed by Hewlett-Packard:
  (c) Copyright [2014-2015] Hewlett-Packard Development Company, L.P
````

### Text 91: NOTICE of mhchem 3.3.0 (in ratex-parser)

Used by: mhchem 3.3.0 (in ratex-parser)

````text
From the comment at the top of contrib/mhchem/mhchem.js in KaTeX 0.16.25
(github.com/KaTeX/KaTeX), from which ratex-parser's mhchem module is ported:

KaTeX mhchem.js

This file implements a KaTeX version of mhchem version 3.3.0.
It is adapted from MathJax/extensions/TeX/mhchem.js
It differs from the MathJax version as follows:
  1. The interface is changed so that it can be called from KaTeX, not MathJax.
  2. \rlap and \llap are replaced with \mathrlap and \mathllap.
  3. Four lines of code are edited in order to use \raisebox instead of \raise.
  4. The reaction arrow code is simplified. All reaction arrows are rendered
     using KaTeX extensible arrows instead of building non-extensible arrows.
  5. \tripledash vertical alignment is slightly adjusted.

  This code, as other KaTeX code, is released under the MIT license.

MathJax/extensions/TeX/mhchem.js

Implements the \ce command for handling chemical formulas
from the mhchem LaTeX package.

Copyright (c) 2011-2015 The MathJax Consortium
Copyright (c) 2015-2018 Martin Hensel

Licensed under the Apache License, Version 2.0 (the "License");
you may not use this file except in compliance with the License.
You may obtain a copy of the License at

    http://www.apache.org/licenses/LICENSE-2.0

Unless required by applicable law or agreed to in writing, software
distributed under the License is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the License for the specific language governing permissions and
limitations under the License.
````

### Text 92: NOTICE of thrift

Used by: thrift 0.17.0

````text
Apache Thrift
Copyright (C) 2006 - 2019, The Apache Software Foundation

This product includes software developed at
The Apache Software Foundation (http://www.apache.org/).
````

### Text 93: Notice in the source of libsqlite3-sys

Used by: libsqlite3-sys 0.30.1

````text
The author disclaims copyright to this source code.  In place of
a legal notice, here is a blessing:

   May you do good and not evil.
   May you find forgiveness for yourself and forgive others.
   May you share freely, never taking more than you give.
````

### Text 94: SIL Open Font License 1.1

Used by: Inter (font)

````text
Copyright (c) 2016 The Inter Project Authors (https://github.com/rsms/inter)

This Font Software is licensed under the SIL Open Font License, Version 1.1.
This license is copied below, and is also available with a FAQ at:
http://scripts.sil.org/OFL

-----------------------------------------------------------
SIL OPEN FONT LICENSE Version 1.1 - 26 February 2007
-----------------------------------------------------------

PREAMBLE
The goals of the Open Font License (OFL) are to stimulate worldwide
development of collaborative font projects, to support the font creation
efforts of academic and linguistic communities, and to provide a free and
open framework in which fonts may be shared and improved in partnership
with others.

The OFL allows the licensed fonts to be used, studied, modified and
redistributed freely as long as they are not sold by themselves. The
fonts, including any derivative works, can be bundled, embedded,
redistributed and/or sold with any software provided that any reserved
names are not used by derivative works. The fonts and derivatives,
however, cannot be released under any other type of license. The
requirement for fonts to remain under this license does not apply
to any document created using the fonts or their derivatives.

DEFINITIONS
"Font Software" refers to the set of files released by the Copyright
Holder(s) under this license and clearly marked as such. This may
include source files, build scripts and documentation.

"Reserved Font Name" refers to any names specified as such after the
copyright statement(s).

"Original Version" refers to the collection of Font Software components as
distributed by the Copyright Holder(s).

"Modified Version" refers to any derivative made by adding to, deleting,
or substituting -- in part or in whole -- any of the components of the
Original Version, by changing formats or by porting the Font Software to a
new environment.

"Author" refers to any designer, engineer, programmer, technical
writer or other person who contributed to the Font Software.

PERMISSION AND CONDITIONS
Permission is hereby granted, free of charge, to any person obtaining
a copy of the Font Software, to use, study, copy, merge, embed, modify,
redistribute, and sell modified and unmodified copies of the Font
Software, subject to the following conditions:

1) Neither the Font Software nor any of its individual components,
in Original or Modified Versions, may be sold by itself.

2) Original or Modified Versions of the Font Software may be bundled,
redistributed and/or sold with any software, provided that each copy
contains the above copyright notice and this license. These can be
included either as stand-alone text files, human-readable headers or
in the appropriate machine-readable metadata fields within text or
binary files as long as those fields can be easily viewed by the user.

3) No Modified Version of the Font Software may use the Reserved Font
Name(s) unless explicit written permission is granted by the corresponding
Copyright Holder. This restriction only applies to the primary font name as
presented to the users.

4) The name(s) of the Copyright Holder(s) or the Author(s) of the Font
Software shall not be used to promote, endorse or advertise any
Modified Version, except to acknowledge the contribution(s) of the
Copyright Holder(s) and the Author(s) or with their explicit written
permission.

5) The Font Software, modified or unmodified, in part or in whole,
must be distributed entirely under this license, and must not be
distributed under any other license. The requirement for fonts to
remain under this license does not apply to any document created
using the Font Software.

TERMINATION
This license becomes null and void if any of the above conditions are
not met.

DISCLAIMER
THE FONT SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO ANY WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT
OF COPYRIGHT, PATENT, TRADEMARK, OR OTHER RIGHT. IN NO EVENT SHALL THE
COPYRIGHT HOLDER BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
INCLUDING ANY GENERAL, SPECIAL, INDIRECT, INCIDENTAL, OR CONSEQUENTIAL
DAMAGES, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
FROM, OUT OF THE USE OR INABILITY TO USE THE FONT SOFTWARE OR FROM
OTHER DEALINGS IN THE FONT SOFTWARE.
````

### Text 95: SIL Open Font License 1.1

Used by: nsh-base 0.6.1

````text
The KaTeX fonts in katex.pack.zst (KaTeX_*.ttf of https://github.com/KaTeX/KaTeX,
unmodified, packed in one zstd-compressed file):

Copyright (c) 2009-2010 Design Science, Inc.
Copyright (c) 2014-2018 Khan Academy

This Font Software is licensed under the SIL Open Font License, Version 1.1.
This license is copied below, and is also available with a FAQ at:
https://openfontlicense.org

SIL OPEN FONT LICENSE Version 1.1 - 26 February 2007
-----------------------------------------------------------

PREAMBLE
The goals of the Open Font License (OFL) are to stimulate worldwide
development of collaborative font projects, to support the font creation
efforts of academic and linguistic communities, and to provide a free and
open framework in which fonts may be shared and improved in partnership
with others.

The OFL allows the licensed fonts to be used, studied, modified and
redistributed freely as long as they are not sold by themselves. The
fonts, including any derivative works, can be bundled, embedded,
redistributed and/or sold with any software provided that any reserved
names are not used by derivative works. The fonts and derivatives,
however, cannot be released under any other type of license. The
requirement for fonts to remain under this license does not apply
to any document created using the fonts or their derivatives.

DEFINITIONS
"Font Software" refers to the set of files released by the Copyright
Holder(s) under this license and clearly marked as such. This may
include source files, build scripts and documentation.

"Reserved Font Name" refers to any names specified as such after the
copyright statement(s).

"Original Version" refers to the collection of Font Software components as
distributed by the Copyright Holder(s).

"Modified Version" refers to any derivative made by adding to, deleting,
or substituting -- in part or in whole -- any of the components of the
Original Version, by changing formats or by porting the Font Software to a
new environment.

"Author" refers to any designer, engineer, programmer, technical
writer or other person who contributed to the Font Software.

PERMISSION & CONDITIONS
Permission is hereby granted, free of charge, to any person obtaining
a copy of the Font Software, to use, study, copy, merge, embed, modify,
redistribute, and sell modified and unmodified copies of the Font
Software, subject to the following conditions:

1) Neither the Font Software nor any of its individual components,
in Original or Modified Versions, may be sold by itself.

2) Original or Modified Versions of the Font Software may be bundled,
redistributed and/or sold with any software, provided that each copy
contains the above copyright notice and this license. These can be
included either as stand-alone text files, human-readable headers or
in the appropriate machine-readable metadata fields within text or
binary files as long as those fields can be easily viewed by the user.

3) No Modified Version of the Font Software may use the Reserved Font
Name(s) unless explicit written permission is granted by the corresponding
Copyright Holder. This restriction only applies to the primary font name as
presented to the users.

4) The name(s) of the Copyright Holder(s) or the Author(s) of the Font
Software shall not be used to promote, endorse or advertise any
Modified Version, except to acknowledge the contribution(s) of the
Copyright Holder(s) and the Author(s) or with their explicit written
permission.

5) The Font Software, modified or unmodified, in part or in whole,
must be distributed entirely under this license, and must not be
distributed under any other license. The requirement for fonts to
remain under this license does not apply to any document created
using the Font Software.

TERMINATION
This license becomes null and void if any of the above conditions are
not met.

DISCLAIMER
THE FONT SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO ANY WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT
OF COPYRIGHT, PATENT, TRADEMARK, OR OTHER RIGHT. IN NO EVENT SHALL THE
COPYRIGHT HOLDER BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
INCLUDING ANY GENERAL, SPECIAL, INDIRECT, INCIDENTAL, OR CONSEQUENTIAL
DAMAGES, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
FROM, OUT OF THE USE OR INABILITY TO USE THE FONT SOFTWARE OR FROM
OTHER DEALINGS IN THE FONT SOFTWARE.
````

### Text 96: SIL Open Font License 1.1

Used by: Roboto Mono (font)

````text
Copyright 2015 The Roboto Mono Project Authors (https://github.com/googlefonts/robotomono)

This Font Software is licensed under the SIL Open Font License, Version 1.1.
This license is copied below, and is also available with a FAQ at:
https://openfontlicense.org


-----------------------------------------------------------
SIL OPEN FONT LICENSE Version 1.1 - 26 February 2007
-----------------------------------------------------------

PREAMBLE
The goals of the Open Font License (OFL) are to stimulate worldwide
development of collaborative font projects, to support the font creation
efforts of academic and linguistic communities, and to provide a free and
open framework in which fonts may be shared and improved in partnership
with others.

The OFL allows the licensed fonts to be used, studied, modified and
redistributed freely as long as they are not sold by themselves. The
fonts, including any derivative works, can be bundled, embedded,
redistributed and/or sold with any software provided that any reserved
names are not used by derivative works. The fonts and derivatives,
however, cannot be released under any other type of license. The
requirement for fonts to remain under this license does not apply
to any document created using the fonts or their derivatives.

DEFINITIONS
"Font Software" refers to the set of files released by the Copyright
Holder(s) under this license and clearly marked as such. This may
include source files, build scripts and documentation.

"Reserved Font Name" refers to any names specified as such after the
copyright statement(s).

"Original Version" refers to the collection of Font Software components as
distributed by the Copyright Holder(s).

"Modified Version" refers to any derivative made by adding to, deleting,
or substituting -- in part or in whole -- any of the components of the
Original Version, by changing formats or by porting the Font Software to a
new environment.

"Author" refers to any designer, engineer, programmer, technical
writer or other person who contributed to the Font Software.

PERMISSION & CONDITIONS
Permission is hereby granted, free of charge, to any person obtaining
a copy of the Font Software, to use, study, copy, merge, embed, modify,
redistribute, and sell modified and unmodified copies of the Font
Software, subject to the following conditions:

1) Neither the Font Software nor any of its individual components,
in Original or Modified Versions, may be sold by itself.

2) Original or Modified Versions of the Font Software may be bundled,
redistributed and/or sold with any software, provided that each copy
contains the above copyright notice and this license. These can be
included either as stand-alone text files, human-readable headers or
in the appropriate machine-readable metadata fields within text or
binary files as long as those fields can be easily viewed by the user.

3) No Modified Version of the Font Software may use the Reserved Font
Name(s) unless explicit written permission is granted by the corresponding
Copyright Holder. This restriction only applies to the primary font name as
presented to the users.

4) The name(s) of the Copyright Holder(s) or the Author(s) of the Font
Software shall not be used to promote, endorse or advertise any
Modified Version, except to acknowledge the contribution(s) of the
Copyright Holder(s) and the Author(s) or with their explicit written
permission.

5) The Font Software, modified or unmodified, in part or in whole,
must be distributed entirely under this license, and must not be
distributed under any other license. The requirement for fonts to
remain under this license does not apply to any document created
using the Font Software.

TERMINATION
This license becomes null and void if any of the above conditions are
not met.

DISCLAIMER
THE FONT SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO ANY WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT
OF COPYRIGHT, PATENT, TRADEMARK, OR OTHER RIGHT. IN NO EVENT SHALL THE
COPYRIGHT HOLDER BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
INCLUDING ANY GENERAL, SPECIAL, INDIRECT, INCIDENTAL, OR CONSEQUENTIAL
DAMAGES, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
FROM, OUT OF THE USE OR INABILITY TO USE THE FONT SOFTWARE OR FROM
OTHER DEALINGS IN THE FONT SOFTWARE.
````

### Text 97: Several licenses: Apache License 2.0, BSD 3-Clause License, ISC License, MIT License

Used by: aws-lc-sys 0.47.0

````text
AWS Libcrypto (AWS-LC)

AWS-LC is a fork of BoringSSL, which is itself a fork of OpenSSL.
Content from these and other sources retains their original licensing,
as described below. New files from AWS-LC are made available under the Apache-2.0 license OR the ISC
license. These licenses are reproduced at the bottom of this file.

```
SPDX-License-Identifier: Apache-2.0 OR ISC
```

================================================================================
BoringSSL
================================================================================

BoringSSL is a Google-maintained fork of OpenSSL. Historically, code
authored by Google for BoringSSL was licensed under the ISC License.
BoringSSL has since relicensed upstream to Apache License 2.0. Existing
AWS-LC code originating from BoringSSL retains its ISC license, while
newer code taken from BoringSSL is licensed under Apache License 2.0.

```
SPDX-License-Identifier: ISC
```

Additional individual contributions to BoringSSL-derived code are
covered under the ISC license:

  - Brian Smith (Copyright 2016)
  - Robert Nagy (Copyright 2022)
  - Arm Ltd (Copyright 2020)

```
SPDX-License-Identifier: Apache-2.0
```

================================================================================
OpenSSL
================================================================================

Code derived from the OpenSSL project is licensed under the
Apache License, Version 2.0.

```
SPDX-License-Identifier: Apache-2.0
```

Some OpenSSL-derived files also carry the original SSLeay copyright:

```
SPDX-License-Identifier: Apache-2.0
```

Portions of OpenSSL-derived code include contributions from:

  - Sun Microsystems, Inc. (Copyright 2002)
  - Nokia (Copyright 2005)
  - Intel Corporation (Copyright 2012-2021)

These contributions are covered under the Apache-2.0 license.

================================================================================
mlkem-native
================================================================================

Code from the mlkem-native project is licensed under Apache License 2.0 or MIT or ISC.

```
SPDX-License-Identifier: Apache-2.0 OR ISC OR MIT
```

================================================================================
mldsa-native
================================================================================

Code from the mldsa-native project is licensed under Apache License 2.0 or MIT or ISC

```
SPDX-License-Identifier: Apache-2.0 OR ISC OR MIT
```

================================================================================
Third-Party Libraries (compiled into libcrypto/libssl)
================================================================================

Fiat Cryptography
-----------------
Synthesizing Correct-by-Construction Code for Cryptographic Primitives.
See third_party/fiat/LICENSE.

```
SPDX-License-Identifier: MIT
```

s2n-bignum
----------
Integer arithmetic routines for cryptography.
See third_party/s2n-bignum/s2n-bignum-imported/LICENSE.

```
SPDX-License-Identifier: Apache-2.0 OR ISC OR MIT-0
```

Note: ML-KEM/SHA3 code within s2n-bignum is licensed as
Apache-2.0 OR ISC OR MIT (with attribution), sourced from the
mlkem-native project.

Jitter Entropy RNG
-------------------
CPU Jitter Random Number Generator Library.
See third_party/jitterentropy/jitterentropy-library/LICENSE.

The Jitter Entropy library is dual-licensed under a BSD-style license
and the GNU General Public License Version 2. Amazon expressly elects
to distribute the package under the 3-Clause BSD License and NOT under
GNU General Public License Version 2.

```
SPDX-License-Identifier: BSD-3-Clause
```

Keccak / AES Reference Implementations
---------------------------------------
Public domain (CC0) contributions.
https://creativecommons.org/public-domain/cc0

Code from sources and by authors listed in comments on top of the respective files.

================================================================================
Third-Party Libraries (NOT compiled into libcrypto/libssl)
================================================================================

The following are used for testing and build tooling only. Distributing
code linked against AWS-LC (libcrypto/libssl) does NOT trigger these
license obligations.

Google Test
-----------
See third_party/googletest/LICENSE.

```
SPDX-License-Identifier: BSD-3-Clause
```

Go Standard Library
-------------------
Code in ssl/test/runner/ is derived from the Go standard library.

```
SPDX-License-Identifier: BSD-3-Clause
```

Wycheproof Test Vectors
------------------------
Project Wycheproof is a community managed repository of test vectors that can be used by cryptography library
developers to test against known attacks, specification inconsistencies, and other various implementation bugs.

See third_party/wycheproof_testvectors/LICENSE.

```
SPDX-License-Identifier: Apache-2.0
```

================================================================================
Full License Texts
================================================================================

Apache License 2.0
------------------
Apache License
Version 2.0, January 2004
http://www.apache.org/licenses/

TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION

    1. Definitions.

        "License" shall mean the terms and conditions for use, reproduction, and distribution as defined by Sections 1 through 9 of this document.

        "Licensor" shall mean the copyright owner or entity authorized by the copyright owner that is granting the License.

        "Legal Entity" shall mean the union of the acting entity and all other entities that control, are controlled by, or are under common control with that entity. For the purposes of this definition, "control" means (i) the power, direct or indirect, to cause the direction or management of such entity, whether by contract or otherwise, or (ii) ownership of fifty percent (50%) or more of the outstanding shares, or (iii) beneficial ownership of such entity.

        "You" (or "Your") shall mean an individual or Legal Entity exercising permissions granted by this License.

        "Source" form shall mean the preferred form for making modifications, including but not limited to software source code, documentation source, and configuration files.

        "Object" form shall mean any form resulting from mechanical transformation or translation of a Source form, including but not limited to compiled object code, generated documentation, and conversions to other media types.

        "Work" shall mean the work of authorship, whether in Source or Object form, made available under the License, as indicated by a copyright notice that is included in or attached to the work (an example is provided in the Appendix below).

        "Derivative Works" shall mean any work, whether in Source or Object form, that is based on (or derived from) the Work and for which the editorial revisions, annotations, elaborations, or other modifications represent, as a whole, an original work of authorship. For the purposes of this License, Derivative Works shall not include works that remain separable from, or merely link (or bind by name) to the interfaces of, the Work and Derivative Works thereof.

        "Contribution" shall mean any work of authorship, including the original version of the Work and any modifications or additions to that Work or Derivative Works thereof, that is intentionally submitted to Licensor for inclusion in the Work by the copyright owner or by an individual or Legal Entity authorized to submit on behalf of the copyright owner. For the purposes of this definition, "submitted" means any form of electronic, verbal, or written communication sent to the Licensor or its representatives, including but not limited to communication on electronic mailing lists, source code control systems, and issue tracking systems that are managed by, or on behalf of, the Licensor for the purpose of discussing and improving the Work, but excluding communication that is conspicuously marked or otherwise designated in writing by the copyright owner as "Not a Contribution."

        "Contributor" shall mean Licensor and any individual or Legal Entity on behalf of whom a Contribution has been received by Licensor and subsequently incorporated within the Work.
    2. Grant of Copyright License. Subject to the terms and conditions of this License, each Contributor hereby grants to You a perpetual, worldwide, non-exclusive, no-charge, royalty-free, irrevocable copyright license to reproduce, prepare Derivative Works of, publicly display, publicly perform, sublicense, and distribute the Work and such Derivative Works in Source or Object form.
    3. Grant of Patent License. Subject to the terms and conditions of this License, each Contributor hereby grants to You a perpetual, worldwide, non-exclusive, no-charge, royalty-free, irrevocable (except as stated in this section) patent license to make, have made, use, offer to sell, sell, import, and otherwise transfer the Work, where such license applies only to those patent claims licensable by such Contributor that are necessarily infringed by their Contribution(s) alone or by combination of their Contribution(s) with the Work to which such Contribution(s) was submitted. If You institute patent litigation against any entity (including a cross-claim or counterclaim in a lawsuit) alleging that the Work or a Contribution incorporated within the Work constitutes direct or contributory patent infringement, then any patent licenses granted to You under this License for that Work shall terminate as of the date such litigation is filed.
    4. Redistribution. You may reproduce and distribute copies of the Work or Derivative Works thereof in any medium, with or without modifications, and in Source or Object form, provided that You meet the following conditions:
        (a) You must give any other recipients of the Work or Derivative Works a copy of this License; and
        (b) You must cause any modified files to carry prominent notices stating that You changed the files; and
        (c) You must retain, in the Source form of any Derivative Works that You distribute, all copyright, patent, trademark, and attribution notices from the Source form of the Work, excluding those notices that do not pertain to any part of the Derivative Works; and
        (d) If the Work includes a "NOTICE" text file as part of its distribution, then any Derivative Works that You distribute must include a readable copy of the attribution notices contained within such NOTICE file, excluding those notices that do not pertain to any part of the Derivative Works, in at least one of the following places: within a NOTICE text file distributed as part of the Derivative Works; within the Source form or documentation, if provided along with the Derivative Works; or, within a display generated by the Derivative Works, if and wherever such third-party notices normally appear. The contents of the NOTICE file are for informational purposes only and do not modify the License. You may add Your own attribution notices within Derivative Works that You distribute, alongside or as an addendum to the NOTICE text from the Work, provided that such additional attribution notices cannot be construed as modifying the License.

    You may add Your own copyright statement to Your modifications and may provide additional or different license terms and conditions for use, reproduction, or distribution of Your modifications, or for any such Derivative Works as a whole, provided Your use, reproduction, and distribution of the Work otherwise complies with the conditions stated in this License.
    5. Submission of Contributions. Unless You explicitly state otherwise, any Contribution intentionally submitted for inclusion in the Work by You to the Licensor shall be under the terms and conditions of this License, without any additional terms or conditions. Notwithstanding the above, nothing herein shall supersede or modify the terms of any separate license agreement you may have executed with Licensor regarding such Contributions.
    6. Trademarks. This License does not grant permission to use the trade names, trademarks, service marks, or product names of the Licensor, except as required for reasonable and customary use in describing the origin of the Work and reproducing the content of the NOTICE file.
    7. Disclaimer of Warranty. Unless required by applicable law or agreed to in writing, Licensor provides the Work (and each Contributor provides its Contributions) on an "AS IS" BASIS, WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied, including, without limitation, any warranties or conditions of TITLE, NON-INFRINGEMENT, MERCHANTABILITY, or FITNESS FOR A PARTICULAR PURPOSE. You are solely responsible for determining the appropriateness of using or redistributing the Work and assume any risks associated with Your exercise of permissions under this License.
    8. Limitation of Liability. In no event and under no legal theory, whether in tort (including negligence), contract, or otherwise, unless required by applicable law (such as deliberate and grossly negligent acts) or agreed to in writing, shall any Contributor be liable to You for damages, including any direct, indirect, special, incidental, or consequential damages of any character arising as a result of this License or out of the use or inability to use the Work (including but not limited to damages for loss of goodwill, work stoppage, computer failure or malfunction, or any and all other commercial damages or losses), even if such Contributor has been advised of the possibility of such damages.
    9. Accepting Warranty or Additional Liability. While redistributing the Work or Derivative Works thereof, You may choose to offer, and charge a fee for, acceptance of support, warranty, indemnity, or other liability obligations and/or rights consistent with this License. However, in accepting such obligations, You may act only on Your own behalf and on Your sole responsibility, not on behalf of any other Contributor, and only if You agree to indemnify, defend, and hold each Contributor harmless for any liability incurred by, or claims asserted against, such Contributor by reason of your accepting any such warranty or additional liability.

END OF TERMS AND CONDITIONS

APPENDIX: How to apply the Apache License to your work.

To apply the Apache License to your work, attach the following boilerplate notice, with the fields enclosed by brackets "[]" replaced with your own identifying information. (Don't include the brackets!) The text should be enclosed in the appropriate comment syntax for the file format. We also recommend that a file or class name and description of purpose be included on the same "printed page" as the copyright notice for easier identification within third-party archives.

Licensed under the Apache License, Version 2.0 (the "License");
you may not use this file except in compliance with the License.
You may obtain a copy of the License at

http://www.apache.org/licenses/LICENSE-2.0

Unless required by applicable law or agreed to in writing, software
distributed under the License is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the License for the specific language governing permissions and
limitations under the License.

ISC License
-----------
Permission to use, copy, modify, and/or distribute this software for
any purpose with or without fee is hereby granted, provided that the
above copyright notice and this permission notice appear in all copies.

THE SOFTWARE IS PROVIDED "AS IS" AND THE AUTHOR DISCLAIMS ALL
WARRANTIES WITH REGARD TO THIS SOFTWARE INCLUDING ALL IMPLIED
WARRANTIES OF MERCHANTABILITY AND FITNESS. IN NO EVENT SHALL THE
AUTHOR BE LIABLE FOR ANY SPECIAL, DIRECT, INDIRECT, OR CONSEQUENTIAL
DAMAGES OR ANY DAMAGES WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR
PROFITS, WHETHER IN AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER
TORTIOUS ACTION, ARISING OUT OF OR IN CONNECTION WITH THE USE OR
PERFORMANCE OF THIS SOFTWARE.

MIT License
-----------
Permission is hereby granted, free of charge, to any person obtaining
a copy of this software and associated documentation files (the
"Software"), to deal in the Software without restriction, including
without limitation the rights to use, copy, modify, merge, publish,
distribute, sublicense, and/or sell copies of the Software, and to
permit persons to whom the Software is furnished to do so, subject to
the following conditions:

The above copyright notice and this permission notice shall be
included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.
IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY
CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT,
TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE
SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.

BSD 3-Clause License
--------------------
Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions
are met:

1. Redistributions of source code must retain the above copyright
   notice, this list of conditions and the following disclaimer.

2. Redistributions in binary form must reproduce the above copyright
   notice, this list of conditions and the following disclaimer in the
   documentation and/or other materials provided with the distribution.

3. Neither the name of the copyright holder nor the names of its
   contributors may be used to endorse or promote products derived
   from this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
"AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
HOLDER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.

MIT No Attribution (MIT-0)
--------------------------
Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the "Software"), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
````

### Text 98: Several licenses: Apache License 2.0, BSD 3-Clause License, MIT License

Used by: crossbeam-channel 0.5.17

````text
===============================================================================

matching.go
https://creativecommons.org/licenses/by/3.0/legalcode

Creative Commons Legal Code

Attribution 3.0 Unported

    CREATIVE COMMONS CORPORATION IS NOT A LAW FIRM AND DOES NOT PROVIDE
    LEGAL SERVICES. DISTRIBUTION OF THIS LICENSE DOES NOT CREATE AN
    ATTORNEY-CLIENT RELATIONSHIP. CREATIVE COMMONS PROVIDES THIS
    INFORMATION ON AN "AS-IS" BASIS. CREATIVE COMMONS MAKES NO WARRANTIES
    REGARDING THE INFORMATION PROVIDED, AND DISCLAIMS LIABILITY FOR
    DAMAGES RESULTING FROM ITS USE.

License

THE WORK (AS DEFINED BELOW) IS PROVIDED UNDER THE TERMS OF THIS CREATIVE
COMMONS PUBLIC LICENSE ("CCPL" OR "LICENSE"). THE WORK IS PROTECTED BY
COPYRIGHT AND/OR OTHER APPLICABLE LAW. ANY USE OF THE WORK OTHER THAN AS
AUTHORIZED UNDER THIS LICENSE OR COPYRIGHT LAW IS PROHIBITED.

BY EXERCISING ANY RIGHTS TO THE WORK PROVIDED HERE, YOU ACCEPT AND AGREE
TO BE BOUND BY THE TERMS OF THIS LICENSE. TO THE EXTENT THIS LICENSE MAY
BE CONSIDERED TO BE A CONTRACT, THE LICENSOR GRANTS YOU THE RIGHTS
CONTAINED HERE IN CONSIDERATION OF YOUR ACCEPTANCE OF SUCH TERMS AND
CONDITIONS.

1. Definitions

 a. "Adaptation" means a work based upon the Work, or upon the Work and
    other pre-existing works, such as a translation, adaptation,
    derivative work, arrangement of music or other alterations of a
    literary or artistic work, or phonogram or performance and includes
    cinematographic adaptations or any other form in which the Work may be
    recast, transformed, or adapted including in any form recognizably
    derived from the original, except that a work that constitutes a
    Collection will not be considered an Adaptation for the purpose of
    this License. For the avoidance of doubt, where the Work is a musical
    work, performance or phonogram, the synchronization of the Work in
    timed-relation with a moving image ("synching") will be considered an
    Adaptation for the purpose of this License.
 b. "Collection" means a collection of literary or artistic works, such as
    encyclopedias and anthologies, or performances, phonograms or
    broadcasts, or other works or subject matter other than works listed
    in Section 1(f) below, which, by reason of the selection and
    arrangement of their contents, constitute intellectual creations, in
    which the Work is included in its entirety in unmodified form along
    with one or more other contributions, each constituting separate and
    independent works in themselves, which together are assembled into a
    collective whole. A work that constitutes a Collection will not be
    considered an Adaptation (as defined above) for the purposes of this
    License.
 c. "Distribute" means to make available to the public the original and
    copies of the Work or Adaptation, as appropriate, through sale or
    other transfer of ownership.
 d. "Licensor" means the individual, individuals, entity or entities that
    offer(s) the Work under the terms of this License.
 e. "Original Author" means, in the case of a literary or artistic work,
    the individual, individuals, entity or entities who created the Work
    or if no individual or entity can be identified, the publisher; and in
    addition (i) in the case of a performance the actors, singers,
    musicians, dancers, and other persons who act, sing, deliver, declaim,
    play in, interpret or otherwise perform literary or artistic works or
    expressions of folklore; (ii) in the case of a phonogram the producer
    being the person or legal entity who first fixes the sounds of a
    performance or other sounds; and, (iii) in the case of broadcasts, the
    organization that transmits the broadcast.
 f. "Work" means the literary and/or artistic work offered under the terms
    of this License including without limitation any production in the
    literary, scientific and artistic domain, whatever may be the mode or
    form of its expression including digital form, such as a book,
    pamphlet and other writing; a lecture, address, sermon or other work
    of the same nature; a dramatic or dramatico-musical work; a
    choreographic work or entertainment in dumb show; a musical
    composition with or without words; a cinematographic work to which are
    assimilated works expressed by a process analogous to cinematography;
    a work of drawing, painting, architecture, sculpture, engraving or
    lithography; a photographic work to which are assimilated works
    expressed by a process analogous to photography; a work of applied
    art; an illustration, map, plan, sketch or three-dimensional work
    relative to geography, topography, architecture or science; a
    performance; a broadcast; a phonogram; a compilation of data to the
    extent it is protected as a copyrightable work; or a work performed by
    a variety or circus performer to the extent it is not otherwise
    considered a literary or artistic work.
 g. "You" means an individual or entity exercising rights under this
    License who has not previously violated the terms of this License with
    respect to the Work, or who has received express permission from the
    Licensor to exercise rights under this License despite a previous
    violation.
 h. "Publicly Perform" means to perform public recitations of the Work and
    to communicate to the public those public recitations, by any means or
    process, including by wire or wireless means or public digital
    performances; to make available to the public Works in such a way that
    members of the public may access these Works from a place and at a
    place individually chosen by them; to perform the Work to the public
    by any means or process and the communication to the public of the
    performances of the Work, including by public digital performance; to
    broadcast and rebroadcast the Work by any means including signs,
    sounds or images.
 i. "Reproduce" means to make copies of the Work by any means including
    without limitation by sound or visual recordings and the right of
    fixation and reproducing fixations of the Work, including storage of a
    protected performance or phonogram in digital form or other electronic
    medium.

2. Fair Dealing Rights. Nothing in this License is intended to reduce,
limit, or restrict any uses free from copyright or rights arising from
limitations or exceptions that are provided for in connection with the
copyright protection under copyright law or other applicable laws.

3. License Grant. Subject to the terms and conditions of this License,
Licensor hereby grants You a worldwide, royalty-free, non-exclusive,
perpetual (for the duration of the applicable copyright) license to
exercise the rights in the Work as stated below:

 a. to Reproduce the Work, to incorporate the Work into one or more
    Collections, and to Reproduce the Work as incorporated in the
    Collections;
 b. to create and Reproduce Adaptations provided that any such Adaptation,
    including any translation in any medium, takes reasonable steps to
    clearly label, demarcate or otherwise identify that changes were made
    to the original Work. For example, a translation could be marked "The
    original work was translated from English to Spanish," or a
    modification could indicate "The original work has been modified.";
 c. to Distribute and Publicly Perform the Work including as incorporated
    in Collections; and,
 d. to Distribute and Publicly Perform Adaptations.
 e. For the avoidance of doubt:

     i. Non-waivable Compulsory License Schemes. In those jurisdictions in
        which the right to collect royalties through any statutory or
        compulsory licensing scheme cannot be waived, the Licensor
        reserves the exclusive right to collect such royalties for any
        exercise by You of the rights granted under this License;
    ii. Waivable Compulsory License Schemes. In those jurisdictions in
        which the right to collect royalties through any statutory or
        compulsory licensing scheme can be waived, the Licensor waives the
        exclusive right to collect such royalties for any exercise by You
        of the rights granted under this License; and,
   iii. Voluntary License Schemes. The Licensor waives the right to
        collect royalties, whether individually or, in the event that the
        Licensor is a member of a collecting society that administers
        voluntary licensing schemes, via that society, from any exercise
        by You of the rights granted under this License.

The above rights may be exercised in all media and formats whether now
known or hereafter devised. The above rights include the right to make
such modifications as are technically necessary to exercise the rights in
other media and formats. Subject to Section 8(f), all rights not expressly
granted by Licensor are hereby reserved.

4. Restrictions. The license granted in Section 3 above is expressly made
subject to and limited by the following restrictions:

 a. You may Distribute or Publicly Perform the Work only under the terms
    of this License. You must include a copy of, or the Uniform Resource
    Identifier (URI) for, this License with every copy of the Work You
    Distribute or Publicly Perform. You may not offer or impose any terms
    on the Work that restrict the terms of this License or the ability of
    the recipient of the Work to exercise the rights granted to that
    recipient under the terms of the License. You may not sublicense the
    Work. You must keep intact all notices that refer to this License and
    to the disclaimer of warranties with every copy of the Work You
    Distribute or Publicly Perform. When You Distribute or Publicly
    Perform the Work, You may not impose any effective technological
    measures on the Work that restrict the ability of a recipient of the
    Work from You to exercise the rights granted to that recipient under
    the terms of the License. This Section 4(a) applies to the Work as
    incorporated in a Collection, but this does not require the Collection
    apart from the Work itself to be made subject to the terms of this
    License. If You create a Collection, upon notice from any Licensor You
    must, to the extent practicable, remove from the Collection any credit
    as required by Section 4(b), as requested. If You create an
    Adaptation, upon notice from any Licensor You must, to the extent
    practicable, remove from the Adaptation any credit as required by
    Section 4(b), as requested.
 b. If You Distribute, or Publicly Perform the Work or any Adaptations or
    Collections, You must, unless a request has been made pursuant to
    Section 4(a), keep intact all copyright notices for the Work and
    provide, reasonable to the medium or means You are utilizing: (i) the
    name of the Original Author (or pseudonym, if applicable) if supplied,
    and/or if the Original Author and/or Licensor designate another party
    or parties (e.g., a sponsor institute, publishing entity, journal) for
    attribution ("Attribution Parties") in Licensor's copyright notice,
    terms of service or by other reasonable means, the name of such party
    or parties; (ii) the title of the Work if supplied; (iii) to the
    extent reasonably practicable, the URI, if any, that Licensor
    specifies to be associated with the Work, unless such URI does not
    refer to the copyright notice or licensing information for the Work;
    and (iv) , consistent with Section 3(b), in the case of an Adaptation,
    a credit identifying the use of the Work in the Adaptation (e.g.,
    "French translation of the Work by Original Author," or "Screenplay
    based on original Work by Original Author"). The credit required by
    this Section 4 (b) may be implemented in any reasonable manner;
    provided, however, that in the case of a Adaptation or Collection, at
    a minimum such credit will appear, if a credit for all contributing
    authors of the Adaptation or Collection appears, then as part of these
    credits and in a manner at least as prominent as the credits for the
    other contributing authors. For the avoidance of doubt, You may only
    use the credit required by this Section for the purpose of attribution
    in the manner set out above and, by exercising Your rights under this
    License, You may not implicitly or explicitly assert or imply any
    connection with, sponsorship or endorsement by the Original Author,
    Licensor and/or Attribution Parties, as appropriate, of You or Your
    use of the Work, without the separate, express prior written
    permission of the Original Author, Licensor and/or Attribution
    Parties.
 c. Except as otherwise agreed in writing by the Licensor or as may be
    otherwise permitted by applicable law, if You Reproduce, Distribute or
    Publicly Perform the Work either by itself or as part of any
    Adaptations or Collections, You must not distort, mutilate, modify or
    take other derogatory action in relation to the Work which would be
    prejudicial to the Original Author's honor or reputation. Licensor
    agrees that in those jurisdictions (e.g. Japan), in which any exercise
    of the right granted in Section 3(b) of this License (the right to
    make Adaptations) would be deemed to be a distortion, mutilation,
    modification or other derogatory action prejudicial to the Original
    Author's honor and reputation, the Licensor will waive or not assert,
    as appropriate, this Section, to the fullest extent permitted by the
    applicable national law, to enable You to reasonably exercise Your
    right under Section 3(b) of this License (right to make Adaptations)
    but not otherwise.

5. Representations, Warranties and Disclaimer

UNLESS OTHERWISE MUTUALLY AGREED TO BY THE PARTIES IN WRITING, LICENSOR
OFFERS THE WORK AS-IS AND MAKES NO REPRESENTATIONS OR WARRANTIES OF ANY
KIND CONCERNING THE WORK, EXPRESS, IMPLIED, STATUTORY OR OTHERWISE,
INCLUDING, WITHOUT LIMITATION, WARRANTIES OF TITLE, MERCHANTIBILITY,
FITNESS FOR A PARTICULAR PURPOSE, NONINFRINGEMENT, OR THE ABSENCE OF
LATENT OR OTHER DEFECTS, ACCURACY, OR THE PRESENCE OF ABSENCE OF ERRORS,
WHETHER OR NOT DISCOVERABLE. SOME JURISDICTIONS DO NOT ALLOW THE EXCLUSION
OF IMPLIED WARRANTIES, SO SUCH EXCLUSION MAY NOT APPLY TO YOU.

6. Limitation on Liability. EXCEPT TO THE EXTENT REQUIRED BY APPLICABLE
LAW, IN NO EVENT WILL LICENSOR BE LIABLE TO YOU ON ANY LEGAL THEORY FOR
ANY SPECIAL, INCIDENTAL, CONSEQUENTIAL, PUNITIVE OR EXEMPLARY DAMAGES
ARISING OUT OF THIS LICENSE OR THE USE OF THE WORK, EVEN IF LICENSOR HAS
BEEN ADVISED OF THE POSSIBILITY OF SUCH DAMAGES.

7. Termination

 a. This License and the rights granted hereunder will terminate
    automatically upon any breach by You of the terms of this License.
    Individuals or entities who have received Adaptations or Collections
    from You under this License, however, will not have their licenses
    terminated provided such individuals or entities remain in full
    compliance with those licenses. Sections 1, 2, 5, 6, 7, and 8 will
    survive any termination of this License.
 b. Subject to the above terms and conditions, the license granted here is
    perpetual (for the duration of the applicable copyright in the Work).
    Notwithstanding the above, Licensor reserves the right to release the
    Work under different license terms or to stop distributing the Work at
    any time; provided, however that any such election will not serve to
    withdraw this License (or any other license that has been, or is
    required to be, granted under the terms of this License), and this
    License will continue in full force and effect unless terminated as
    stated above.

8. Miscellaneous

 a. Each time You Distribute or Publicly Perform the Work or a Collection,
    the Licensor offers to the recipient a license to the Work on the same
    terms and conditions as the license granted to You under this License.
 b. Each time You Distribute or Publicly Perform an Adaptation, Licensor
    offers to the recipient a license to the original Work on the same
    terms and conditions as the license granted to You under this License.
 c. If any provision of this License is invalid or unenforceable under
    applicable law, it shall not affect the validity or enforceability of
    the remainder of the terms of this License, and without further action
    by the parties to this agreement, such provision shall be reformed to
    the minimum extent necessary to make such provision valid and
    enforceable.
 d. No term or provision of this License shall be deemed waived and no
    breach consented to unless such waiver or consent shall be in writing
    and signed by the party to be charged with such waiver or consent.
 e. This License constitutes the entire agreement between the parties with
    respect to the Work licensed here. There are no understandings,
    agreements or representations with respect to the Work not specified
    here. Licensor shall not be bound by any additional provisions that
    may appear in any communication from You. This License may not be
    modified without the mutual written agreement of the Licensor and You.
 f. The rights granted under, and the subject matter referenced, in this
    License were drafted utilizing the terminology of the Berne Convention
    for the Protection of Literary and Artistic Works (as amended on
    September 28, 1979), the Rome Convention of 1961, the WIPO Copyright
    Treaty of 1996, the WIPO Performances and Phonograms Treaty of 1996
    and the Universal Copyright Convention (as revised on July 24, 1971).
    These rights and subject matter take effect in the relevant
    jurisdiction in which the License terms are sought to be enforced
    according to the corresponding provisions of the implementation of
    those treaty provisions in the applicable national law. If the
    standard suite of rights granted under applicable copyright law
    includes additional rights not granted under this License, such
    additional rights are deemed to be included in the License; this
    License is not intended to restrict the license of any rights under
    applicable law.


Creative Commons Notice

    Creative Commons is not a party to this License, and makes no warranty
    whatsoever in connection with the Work. Creative Commons will not be
    liable to You or any party on any legal theory for any damages
    whatsoever, including without limitation any general, special,
    incidental or consequential damages arising in connection to this
    license. Notwithstanding the foregoing two (2) sentences, if Creative
    Commons has expressly identified itself as the Licensor hereunder, it
    shall have all rights and obligations of Licensor.

    Except for the limited purpose of indicating to the public that the
    Work is licensed under the CCPL, Creative Commons does not authorize
    the use by either party of the trademark "Creative Commons" or any
    related trademark or logo of Creative Commons without the prior
    written consent of Creative Commons. Any permitted use will be in
    compliance with Creative Commons' then-current trademark usage
    guidelines, as may be published on its website or otherwise made
    available upon request from time to time. For the avoidance of doubt,
    this trademark restriction does not form part of this License.

    Creative Commons may be contacted at https://creativecommons.org/.

===============================================================================

The Go Programming Language
https://golang.org/LICENSE

Copyright (c) 2009 The Go Authors. All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are
met:

   * Redistributions of source code must retain the above copyright
notice, this list of conditions and the following disclaimer.
   * Redistributions in binary form must reproduce the above
copyright notice, this list of conditions and the following disclaimer
in the documentation and/or other materials provided with the
distribution.
   * Neither the name of Google Inc. nor the names of its
contributors may be used to endorse or promote products derived from
this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
"AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.

===============================================================================

The Rust Programming Language
https://github.com/rust-lang/rust/blob/master/LICENSE-MIT

Permission is hereby granted, free of charge, to any
person obtaining a copy of this software and associated
documentation files (the "Software"), to deal in the
Software without restriction, including without
limitation the rights to use, copy, modify, merge,
publish, distribute, sublicense, and/or sell copies of
the Software, and to permit persons to whom the Software
is furnished to do so, subject to the following
conditions:

The above copyright notice and this permission notice
shall be included in all copies or substantial portions
of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF
ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED
TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A
PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT
SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY
CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION
OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR
IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
DEALINGS IN THE SOFTWARE.

===============================================================================

The Rust Programming Language
https://github.com/rust-lang/rust/blob/master/LICENSE-APACHE

                              Apache License
                        Version 2.0, January 2004
                     http://www.apache.org/licenses/

TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION

1. Definitions.

   "License" shall mean the terms and conditions for use, reproduction,
   and distribution as defined by Sections 1 through 9 of this document.

   "Licensor" shall mean the copyright owner or entity authorized by
   the copyright owner that is granting the License.

   "Legal Entity" shall mean the union of the acting entity and all
   other entities that control, are controlled by, or are under common
   control with that entity. For the purposes of this definition,
   "control" means (i) the power, direct or indirect, to cause the
   direction or management of such entity, whether by contract or
   otherwise, or (ii) ownership of fifty percent (50%) or more of the
   outstanding shares, or (iii) beneficial ownership of such entity.

   "You" (or "Your") shall mean an individual or Legal Entity
   exercising permissions granted by this License.

   "Source" form shall mean the preferred form for making modifications,
   including but not limited to software source code, documentation
   source, and configuration files.

   "Object" form shall mean any form resulting from mechanical
   transformation or translation of a Source form, including but
   not limited to compiled object code, generated documentation,
   and conversions to other media types.

   "Work" shall mean the work of authorship, whether in Source or
   Object form, made available under the License, as indicated by a
   copyright notice that is included in or attached to the work
   (an example is provided in the Appendix below).

   "Derivative Works" shall mean any work, whether in Source or Object
   form, that is based on (or derived from) the Work and for which the
   editorial revisions, annotations, elaborations, or other modifications
   represent, as a whole, an original work of authorship. For the purposes
   of this License, Derivative Works shall not include works that remain
   separable from, or merely link (or bind by name) to the interfaces of,
   the Work and Derivative Works thereof.

   "Contribution" shall mean any work of authorship, including
   the original version of the Work and any modifications or additions
   to that Work or Derivative Works thereof, that is intentionally
   submitted to Licensor for inclusion in the Work by the copyright owner
   or by an individual or Legal Entity authorized to submit on behalf of
   the copyright owner. For the purposes of this definition, "submitted"
   means any form of electronic, verbal, or written communication sent
   to the Licensor or its representatives, including but not limited to
   communication on electronic mailing lists, source code control systems,
   and issue tracking systems that are managed by, or on behalf of, the
   Licensor for the purpose of discussing and improving the Work, but
   excluding communication that is conspicuously marked or otherwise
   designated in writing by the copyright owner as "Not a Contribution."

   "Contributor" shall mean Licensor and any individual or Legal Entity
   on behalf of whom a Contribution has been received by Licensor and
   subsequently incorporated within the Work.

2. Grant of Copyright License. Subject to the terms and conditions of
   this License, each Contributor hereby grants to You a perpetual,
   worldwide, non-exclusive, no-charge, royalty-free, irrevocable
   copyright license to reproduce, prepare Derivative Works of,
   publicly display, publicly perform, sublicense, and distribute the
   Work and such Derivative Works in Source or Object form.

3. Grant of Patent License. Subject to the terms and conditions of
   this License, each Contributor hereby grants to You a perpetual,
   worldwide, non-exclusive, no-charge, royalty-free, irrevocable
   (except as stated in this section) patent license to make, have made,
   use, offer to sell, sell, import, and otherwise transfer the Work,
   where such license applies only to those patent claims licensable
   by such Contributor that are necessarily infringed by their
   Contribution(s) alone or by combination of their Contribution(s)
   with the Work to which such Contribution(s) was submitted. If You
   institute patent litigation against any entity (including a
   cross-claim or counterclaim in a lawsuit) alleging that the Work
   or a Contribution incorporated within the Work constitutes direct
   or contributory patent infringement, then any patent licenses
   granted to You under this License for that Work shall terminate
   as of the date such litigation is filed.

4. Redistribution. You may reproduce and distribute copies of the
   Work or Derivative Works thereof in any medium, with or without
   modifications, and in Source or Object form, provided that You
   meet the following conditions:

   (a) You must give any other recipients of the Work or
       Derivative Works a copy of this License; and

   (b) You must cause any modified files to carry prominent notices
       stating that You changed the files; and

   (c) You must retain, in the Source form of any Derivative Works
       that You distribute, all copyright, patent, trademark, and
       attribution notices from the Source form of the Work,
       excluding those notices that do not pertain to any part of
       the Derivative Works; and

   (d) If the Work includes a "NOTICE" text file as part of its
       distribution, then any Derivative Works that You distribute must
       include a readable copy of the attribution notices contained
       within such NOTICE file, excluding those notices that do not
       pertain to any part of the Derivative Works, in at least one
       of the following places: within a NOTICE text file distributed
       as part of the Derivative Works; within the Source form or
       documentation, if provided along with the Derivative Works; or,
       within a display generated by the Derivative Works, if and
       wherever such third-party notices normally appear. The contents
       of the NOTICE file are for informational purposes only and
       do not modify the License. You may add Your own attribution
       notices within Derivative Works that You distribute, alongside
       or as an addendum to the NOTICE text from the Work, provided
       that such additional attribution notices cannot be construed
       as modifying the License.

   You may add Your own copyright statement to Your modifications and
   may provide additional or different license terms and conditions
   for use, reproduction, or distribution of Your modifications, or
   for any such Derivative Works as a whole, provided Your use,
   reproduction, and distribution of the Work otherwise complies with
   the conditions stated in this License.

5. Submission of Contributions. Unless You explicitly state otherwise,
   any Contribution intentionally submitted for inclusion in the Work
   by You to the Licensor shall be under the terms and conditions of
   this License, without any additional terms or conditions.
   Notwithstanding the above, nothing herein shall supersede or modify
   the terms of any separate license agreement you may have executed
   with Licensor regarding such Contributions.

6. Trademarks. This License does not grant permission to use the trade
   names, trademarks, service marks, or product names of the Licensor,
   except as required for reasonable and customary use in describing the
   origin of the Work and reproducing the content of the NOTICE file.

7. Disclaimer of Warranty. Unless required by applicable law or
   agreed to in writing, Licensor provides the Work (and each
   Contributor provides its Contributions) on an "AS IS" BASIS,
   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or
   implied, including, without limitation, any warranties or conditions
   of TITLE, NON-INFRINGEMENT, MERCHANTABILITY, or FITNESS FOR A
   PARTICULAR PURPOSE. You are solely responsible for determining the
   appropriateness of using or redistributing the Work and assume any
   risks associated with Your exercise of permissions under this License.

8. Limitation of Liability. In no event and under no legal theory,
   whether in tort (including negligence), contract, or otherwise,
   unless required by applicable law (such as deliberate and grossly
   negligent acts) or agreed to in writing, shall any Contributor be
   liable to You for damages, including any direct, indirect, special,
   incidental, or consequential damages of any character arising as a
   result of this License or out of the use or inability to use the
   Work (including but not limited to damages for loss of goodwill,
   work stoppage, computer failure or malfunction, or any and all
   other commercial damages or losses), even if such Contributor
   has been advised of the possibility of such damages.

9. Accepting Warranty or Additional Liability. While redistributing
   the Work or Derivative Works thereof, You may choose to offer,
   and charge a fee for, acceptance of support, warranty, indemnity,
   or other liability obligations and/or rights consistent with this
   License. However, in accepting such obligations, You may act only
   on Your own behalf and on Your sole responsibility, not on behalf
   of any other Contributor, and only if You agree to indemnify,
   defend, and hold each Contributor harmless for any liability
   incurred by, or claims asserted against, such Contributor by reason
   of your accepting any such warranty or additional liability.

END OF TERMS AND CONDITIONS

APPENDIX: How to apply the Apache License to your work.

   To apply the Apache License to your work, attach the following
   boilerplate notice, with the fields enclosed by brackets "[]"
   replaced with your own identifying information. (Don't include
   the brackets!)  The text should be enclosed in the appropriate
   comment syntax for the file format. We also recommend that a
   file or class name and description of purpose be included on the
   same "printed page" as the copyright notice for easier
   identification within third-party archives.

Copyright [yyyy] [name of copyright owner]

Licensed under the Apache License, Version 2.0 (the "License");
you may not use this file except in compliance with the License.
You may obtain a copy of the License at

	http://www.apache.org/licenses/LICENSE-2.0

Unless required by applicable law or agreed to in writing, software
distributed under the License is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the License for the specific language governing permissions and
limitations under the License.
````

### Text 99: Several licenses: Apache License 2.0, Boost Software License 1.0, BSD 3-Clause License, MIT License

Used by: lexical-core 1.0.6, lexical-parse-float 1.0.6, lexical-parse-integer 1.0.6, lexical-write-float 1.0.6, lexical-write-integer 1.0.6

````text
# Licensing

Lexical is dual licensed under the Apache 2.0 license as well as the MIT
license. See the LICENCE-MIT and the LICENCE-APACHE files for the licenses.

Other licensing terms may apply, as described in depth below for various features and functionality. All assume use of `lexical` or `lexical-core`.

## `write-floats, not(compact)`

`lexical-write-float/src/algorithm.rs` is a direct port of the reference C++ implementation of Dragonbox, found [here](https://github.com/jk-jeon/dragonbox/).
This code (used if the `write-floats` feature is enabled and the `compact` feature is disabled) is subject to a [Boost Software License](https://github.com/jk-jeon/dragonbox/blob/71993f55067a89f4b4e27591605e21521f5c61be/LICENSE-Boost) and a modified [Apache2 license](https://github.com/jk-jeon/dragonbox/blob/71993f55067a89f4b4e27591605e21521f5c61be/LICENSE-Apache2-LLVM), shown in the [Boost Software License](#boost-software-license) and [Apache2 With LLVM Exceptions](#apache2-with-llvm-exceptions) sections below.

## `write-floats, compact`

`lexical-write-float/src/compact.rs` is a direct port of a C++ implementation of the Grisu algorithm, found [here](https://github.com/night-shift/fpconv/).
This code (used if both the `write-floats` and `compact` features are enabled) is subject to a [MIT License](https://github.com/night-shift/fpconv/blob/dfeb7e938fb85fb5eca130b84f856705ced75012/license), shown in the [fpconv License](#fpconv-license) section below.

## `write-floats, radix`

`lexical-write-float/src/radix.rs` is adapted from the V8 implementation found [here](). This code (used if both the `parse-floats` and `radix` features are enabled) is subject to a [3-clause BSD license](https://github.com/v8/v8/blob/f80bfeaf0792652bfbc1f174d5a7b8ab8bc0cbbd/LICENSE.v8), shown in the [V8 License](#v8-license) section below.

## `parse-floats, compact`

`lexical-parse-float/src/bellerophon.rs` is loosely based off the Golang implementation,
found [here](https://github.com/golang/go/blob/b10849fbb97a2244c086991b4623ae9f32c212d0/src/strconv/extfloat.go). This code (used if both the `parse-floats` and `compact` features are enabled) is subject to a [3-clause BSD license](https://github.com/golang/go/blob/b10849fbb97a2244c086991b4623ae9f32c212d0/LICENSE), shown in the [Go License](#go-license) section below.

# License Terms

This contains complete copies of the licensing terms for the feature-dependent code described above.

## Go License

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are
met:

* Redistributions of source code must retain the above copyright notice, this list of conditions and the following disclaimer.
* Redistributions in binary form must reproduce the above copyright notice, this list of conditions and the following disclaimer in the documentation and/or other materials provided with the distribution.
* Neither the name of Google Inc. nor the names of its contributors may be used to endorse or promote products derived from this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
"AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.

## Boost Software License

Boost Software License - Version 1.0 - August 17th, 2003

Permission is hereby granted, free of charge, to any person or organization
obtaining a copy of the software and accompanying documentation covered by
this license (the "Software") to use, reproduce, display, distribute,
execute, and transmit the Software, and to prepare derivative works of the
Software, and to permit third-parties to whom the Software is furnished to
do so, all subject to the following:

The copyright notices in the Software and this entire statement, including
the above license grant, this restriction and the following disclaimer,
must be included in all copies of the Software, in whole or in part, and
all derivative works of the Software, unless such copies or derivative
works are solely in the form of machine-executable object code generated by
a source language processor.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE, TITLE AND NON-INFRINGEMENT. IN NO EVENT
SHALL THE COPYRIGHT HOLDERS OR ANYONE DISTRIBUTING THE SOFTWARE BE LIABLE
FOR ANY DAMAGES OR OTHER LIABILITY, WHETHER IN CONTRACT, TORT OR OTHERWISE,
ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
DEALINGS IN THE SOFTWARE.

## Apache2 With LLVM Exceptions

_Version 2.0, January 2004_
_&lt;<http://www.apache.org/licenses/>&gt;_

### Terms and Conditions for use, reproduction, and distribution

#### 1. Definitions

“License” shall mean the terms and conditions for use, reproduction, and
distribution as defined by Sections 1 through 9 of this document.

“Licensor” shall mean the copyright owner or entity authorized by the copyright
owner that is granting the License.

“Legal Entity” shall mean the union of the acting entity and all other entities
that control, are controlled by, or are under common control with that entity.
For the purposes of this definition, “control” means **(i)** the power, direct or
indirect, to cause the direction or management of such entity, whether by
contract or otherwise, or **(ii)** ownership of fifty percent (50%) or more of the
outstanding shares, or **(iii)** beneficial ownership of such entity.

“You” (or “Your”) shall mean an individual or Legal Entity exercising
permissions granted by this License.

“Source” form shall mean the preferred form for making modifications, including
but not limited to software source code, documentation source, and configuration
files.

“Object” form shall mean any form resulting from mechanical transformation or
translation of a Source form, including but not limited to compiled object code,
generated documentation, and conversions to other media types.

“Work” shall mean the work of authorship, whether in Source or Object form, made
available under the License, as indicated by a copyright notice that is included
in or attached to the work (an example is provided in the Appendix below).

“Derivative Works” shall mean any work, whether in Source or Object form, that
is based on (or derived from) the Work and for which the editorial revisions,
annotations, elaborations, or other modifications represent, as a whole, an
original work of authorship. For the purposes of this License, Derivative Works
shall not include works that remain separable from, or merely link (or bind by
name) to the interfaces of, the Work and Derivative Works thereof.

“Contribution” shall mean any work of authorship, including the original version
of the Work and any modifications or additions to that Work or Derivative Works
thereof, that is intentionally submitted to Licensor for inclusion in the Work
by the copyright owner or by an individual or Legal Entity authorized to submit
on behalf of the copyright owner. For the purposes of this definition,
“submitted” means any form of electronic, verbal, or written communication sent
to the Licensor or its representatives, including but not limited to
communication on electronic mailing lists, source code control systems, and
issue tracking systems that are managed by, or on behalf of, the Licensor for
the purpose of discussing and improving the Work, but excluding communication
that is conspicuously marked or otherwise designated in writing by the copyright
owner as “Not a Contribution.”

“Contributor” shall mean Licensor and any individual or Legal Entity on behalf
of whom a Contribution has been received by Licensor and subsequently
incorporated within the Work.

#### 2. Grant of Copyright License

Subject to the terms and conditions of this License, each Contributor hereby
grants to You a perpetual, worldwide, non-exclusive, no-charge, royalty-free,
irrevocable copyright license to reproduce, prepare Derivative Works of,
publicly display, publicly perform, sublicense, and distribute the Work and such
Derivative Works in Source or Object form.

#### 3. Grant of Patent License

Subject to the terms and conditions of this License, each Contributor hereby
grants to You a perpetual, worldwide, non-exclusive, no-charge, royalty-free,
irrevocable (except as stated in this section) patent license to make, have
made, use, offer to sell, sell, import, and otherwise transfer the Work, where
such license applies only to those patent claims licensable by such Contributor
that are necessarily infringed by their Contribution(s) alone or by combination
of their Contribution(s) with the Work to which such Contribution(s) was
submitted. If You institute patent litigation against any entity (including a
cross-claim or counterclaim in a lawsuit) alleging that the Work or a
Contribution incorporated within the Work constitutes direct or contributory
patent infringement, then any patent licenses granted to You under this License
for that Work shall terminate as of the date such litigation is filed.

#### 4. Redistribution

You may reproduce and distribute copies of the Work or Derivative Works thereof
in any medium, with or without modifications, and in Source or Object form,
provided that You meet the following conditions:

* **(a)** You must give any other recipients of the Work or Derivative Works a copy of
this License; and
* **(b)** You must cause any modified files to carry prominent notices stating that You
changed the files; and
* **(c)** You must retain, in the Source form of any Derivative Works that You distribute,
all copyright, patent, trademark, and attribution notices from the Source form
of the Work, excluding those notices that do not pertain to any part of the
Derivative Works; and
* **(d)** If the Work includes a “NOTICE” text file as part of its distribution, then any
Derivative Works that You distribute must include a readable copy of the
attribution notices contained within such NOTICE file, excluding those notices
that do not pertain to any part of the Derivative Works, in at least one of the
following places: within a NOTICE text file distributed as part of the
Derivative Works; within the Source form or documentation, if provided along
with the Derivative Works; or, within a display generated by the Derivative
Works, if and wherever such third-party notices normally appear. The contents of
the NOTICE file are for informational purposes only and do not modify the
License. You may add Your own attribution notices within Derivative Works that
You distribute, alongside or as an addendum to the NOTICE text from the Work,
provided that such additional attribution notices cannot be construed as
modifying the License.

You may add Your own copyright statement to Your modifications and may provide
additional or different license terms and conditions for use, reproduction, or
distribution of Your modifications, or for any such Derivative Works as a whole,
provided Your use, reproduction, and distribution of the Work otherwise complies
with the conditions stated in this License.

#### 5. Submission of Contributions

Unless You explicitly state otherwise, any Contribution intentionally submitted
for inclusion in the Work by You to the Licensor shall be under the terms and
conditions of this License, without any additional terms or conditions.
Notwithstanding the above, nothing herein shall supersede or modify the terms of
any separate license agreement you may have executed with Licensor regarding
such Contributions.

#### 6. Trademarks

This License does not grant permission to use the trade names, trademarks,
service marks, or product names of the Licensor, except as required for
reasonable and customary use in describing the origin of the Work and
reproducing the content of the NOTICE file.

#### 7. Disclaimer of Warranty

Unless required by applicable law or agreed to in writing, Licensor provides the
Work (and each Contributor provides its Contributions) on an “AS IS” BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied,
including, without limitation, any warranties or conditions of TITLE,
NON-INFRINGEMENT, MERCHANTABILITY, or FITNESS FOR A PARTICULAR PURPOSE. You are
solely responsible for determining the appropriateness of using or
redistributing the Work and assume any risks associated with Your exercise of
permissions under this License.

#### 8. Limitation of Liability

In no event and under no legal theory, whether in tort (including negligence),
contract, or otherwise, unless required by applicable law (such as deliberate
and grossly negligent acts) or agreed to in writing, shall any Contributor be
liable to You for damages, including any direct, indirect, special, incidental,
or consequential damages of any character arising as a result of this License or
out of the use or inability to use the Work (including but not limited to
damages for loss of goodwill, work stoppage, computer failure or malfunction, or
any and all other commercial damages or losses), even if such Contributor has
been advised of the possibility of such damages.

#### 9. Accepting Warranty or Additional Liability

While redistributing the Work or Derivative Works thereof, You may choose to
offer, and charge a fee for, acceptance of support, warranty, indemnity, or
other liability obligations and/or rights consistent with this License. However,
in accepting such obligations, You may act only on Your own behalf and on Your
sole responsibility, not on behalf of any other Contributor, and only if You
agree to indemnify, defend, and hold each Contributor harmless for any liability
incurred by, or claims asserted against, such Contributor by reason of your
accepting any such warranty or additional liability.

_END OF TERMS AND CONDITIONS_

### APPENDIX: How to apply the Apache License to your work

To apply the Apache License to your work, attach the following boilerplate
notice, with the fields enclosed by brackets `[]` replaced with your own
identifying information. (Don't include the brackets!) The text should be
enclosed in the appropriate comment syntax for the file format. We also
recommend that a file or class name and description of purpose be included on
the same “printed page” as the copyright notice for easier identification within
third-party archives.

    Licensed under the Apache License, Version 2.0 (the "License");
    you may not use this file except in compliance with the License.
    You may obtain a copy of the License at

      http://www.apache.org/licenses/LICENSE-2.0

    Unless required by applicable law or agreed to in writing, software
    distributed under the License is distributed on an "AS IS" BASIS,
    WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
    See the License for the specific language governing permissions and
    limitations under the License.

### LLVM Exceptions to the Apache 2.0 License

As an exception, if, as a result of your compiling your source code, portions
of this Software are embedded into an Object form of such source code, you
may redistribute such embedded portions in such Object form without complying
with the conditions of Sections 4(a), 4(b) and 4(d) of the License.

In addition, if you combine or link compiled forms of this Software with
software that is licensed under the GPLv2 ("Combined Software") and if a
court of competent jurisdiction determines that the patent provision (Section
3), the indemnity provision (Section 9) or other Section of the License
conflicts with the conditions of the GPLv2, you may retroactively and
prospectively choose to deem waived or otherwise exclude such Section(s) of
the License, but only in their entirety and only with respect to the Combined
Software.

## V8 License

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are
met:

* Redistributions of source code must retain the above copyright notice, this list of conditions and the following disclaimer.
* Redistributions in binary form must reproduce the above copyright notice, this list of conditions and the following disclaimer in the documentation and/or other materials provided with the distribution.
* Neither the name of Google Inc. nor the names of its contributors may be used to endorse or promote products derived from this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
"AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.

## fpconv License

The MIT License

Permission is hereby granted, free of charge, to any person obtaining
a copy of this software and associated documentation files (the
"Software"), to deal in the Software without restriction, including
without limitation the rights to use, copy, modify, merge, publish,
distribute, sublicense, and/or sell copies of the Software, and to
permit persons to whom the Software is furnished to do so, subject to
the following conditions:

The above copyright notice and this permission notice shall be
included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE
LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION
OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION
WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
````

### Text 100: Several licenses: Apache License 2.0, ISC License

Used by: aws-lc-rs 1.19.0

````text
SPDX-License-Identifier: ISC AND (Apache-2.0 OR ISC)


Apache 2.0 license
-------------------------------------


                                 Apache License
                           Version 2.0, January 2004
                        http://www.apache.org/licenses/

   TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION

   1. Definitions.

      "License" shall mean the terms and conditions for use, reproduction,
      and distribution as defined by Sections 1 through 9 of this document.

      "Licensor" shall mean the copyright owner or entity authorized by
      the copyright owner that is granting the License.

      "Legal Entity" shall mean the union of the acting entity and all
      other entities that control, are controlled by, or are under common
      control with that entity. For the purposes of this definition,
      "control" means (i) the power, direct or indirect, to cause the
      direction or management of such entity, whether by contract or
      otherwise, or (ii) ownership of fifty percent (50%) or more of the
      outstanding shares, or (iii) beneficial ownership of such entity.

      "You" (or "Your") shall mean an individual or Legal Entity
      exercising permissions granted by this License.

      "Source" form shall mean the preferred form for making modifications,
      including but not limited to software source code, documentation
      source, and configuration files.

      "Object" form shall mean any form resulting from mechanical
      transformation or translation of a Source form, including but
      not limited to compiled object code, generated documentation,
      and conversions to other media types.

      "Work" shall mean the work of authorship, whether in Source or
      Object form, made available under the License, as indicated by a
      copyright notice that is included in or attached to the work
      (an example is provided in the Appendix below).

      "Derivative Works" shall mean any work, whether in Source or Object
      form, that is based on (or derived from) the Work and for which the
      editorial revisions, annotations, elaborations, or other modifications
      represent, as a whole, an original work of authorship. For the purposes
      of this License, Derivative Works shall not include works that remain
      separable from, or merely link (or bind by name) to the interfaces of,
      the Work and Derivative Works thereof.

      "Contribution" shall mean any work of authorship, including
      the original version of the Work and any modifications or additions
      to that Work or Derivative Works thereof, that is intentionally
      submitted to Licensor for inclusion in the Work by the copyright owner
      or by an individual or Legal Entity authorized to submit on behalf of
      the copyright owner. For the purposes of this definition, "submitted"
      means any form of electronic, verbal, or written communication sent
      to the Licensor or its representatives, including but not limited to
      communication on electronic mailing lists, source code control systems,
      and issue tracking systems that are managed by, or on behalf of, the
      Licensor for the purpose of discussing and improving the Work, but
      excluding communication that is conspicuously marked or otherwise
      designated in writing by the copyright owner as "Not a Contribution."

      "Contributor" shall mean Licensor and any individual or Legal Entity
      on behalf of whom a Contribution has been received by Licensor and
      subsequently incorporated within the Work.

   2. Grant of Copyright License. Subject to the terms and conditions of
      this License, each Contributor hereby grants to You a perpetual,
      worldwide, non-exclusive, no-charge, royalty-free, irrevocable
      copyright license to reproduce, prepare Derivative Works of,
      publicly display, publicly perform, sublicense, and distribute the
      Work and such Derivative Works in Source or Object form.

   3. Grant of Patent License. Subject to the terms and conditions of
      this License, each Contributor hereby grants to You a perpetual,
      worldwide, non-exclusive, no-charge, royalty-free, irrevocable
      (except as stated in this section) patent license to make, have made,
      use, offer to sell, sell, import, and otherwise transfer the Work,
      where such license applies only to those patent claims licensable
      by such Contributor that are necessarily infringed by their
      Contribution(s) alone or by combination of their Contribution(s)
      with the Work to which such Contribution(s) was submitted. If You
      institute patent litigation against any entity (including a
      cross-claim or counterclaim in a lawsuit) alleging that the Work
      or a Contribution incorporated within the Work constitutes direct
      or contributory patent infringement, then any patent licenses
      granted to You under this License for that Work shall terminate
      as of the date such litigation is filed.

   4. Redistribution. You may reproduce and distribute copies of the
      Work or Derivative Works thereof in any medium, with or without
      modifications, and in Source or Object form, provided that You
      meet the following conditions:

      (a) You must give any other recipients of the Work or
          Derivative Works a copy of this License; and

      (b) You must cause any modified files to carry prominent notices
          stating that You changed the files; and

      (c) You must retain, in the Source form of any Derivative Works
          that You distribute, all copyright, patent, trademark, and
          attribution notices from the Source form of the Work,
          excluding those notices that do not pertain to any part of
          the Derivative Works; and

      (d) If the Work includes a "NOTICE" text file as part of its
          distribution, then any Derivative Works that You distribute must
          include a readable copy of the attribution notices contained
          within such NOTICE file, excluding those notices that do not
          pertain to any part of the Derivative Works, in at least one
          of the following places: within a NOTICE text file distributed
          as part of the Derivative Works; within the Source form or
          documentation, if provided along with the Derivative Works; or,
          within a display generated by the Derivative Works, if and
          wherever such third-party notices normally appear. The contents
          of the NOTICE file are for informational purposes only and
          do not modify the License. You may add Your own attribution
          notices within Derivative Works that You distribute, alongside
          or as an addendum to the NOTICE text from the Work, provided
          that such additional attribution notices cannot be construed
          as modifying the License.

      You may add Your own copyright statement to Your modifications and
      may provide additional or different license terms and conditions
      for use, reproduction, or distribution of Your modifications, or
      for any such Derivative Works as a whole, provided Your use,
      reproduction, and distribution of the Work otherwise complies with
      the conditions stated in this License.

   5. Submission of Contributions. Unless You explicitly state otherwise,
      any Contribution intentionally submitted for inclusion in the Work
      by You to the Licensor shall be under the terms and conditions of
      this License, without any additional terms or conditions.
      Notwithstanding the above, nothing herein shall supersede or modify
      the terms of any separate license agreement you may have executed
      with Licensor regarding such Contributions.

   6. Trademarks. This License does not grant permission to use the trade
      names, trademarks, service marks, or product names of the Licensor,
      except as required for reasonable and customary use in describing the
      origin of the Work and reproducing the content of the NOTICE file.

   7. Disclaimer of Warranty. Unless required by applicable law or
      agreed to in writing, Licensor provides the Work (and each
      Contributor provides its Contributions) on an "AS IS" BASIS,
      WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or
      implied, including, without limitation, any warranties or conditions
      of TITLE, NON-INFRINGEMENT, MERCHANTABILITY, or FITNESS FOR A
      PARTICULAR PURPOSE. You are solely responsible for determining the
      appropriateness of using or redistributing the Work and assume any
      risks associated with Your exercise of permissions under this License.

   8. Limitation of Liability. In no event and under no legal theory,
      whether in tort (including negligence), contract, or otherwise,
      unless required by applicable law (such as deliberate and grossly
      negligent acts) or agreed to in writing, shall any Contributor be
      liable to You for damages, including any direct, indirect, special,
      incidental, or consequential damages of any character arising as a
      result of this License or out of the use or inability to use the
      Work (including but not limited to damages for loss of goodwill,
      work stoppage, computer failure or malfunction, or any and all
      other commercial damages or losses), even if such Contributor
      has been advised of the possibility of such damages.

   9. Accepting Warranty or Additional Liability. While redistributing
      the Work or Derivative Works thereof, You may choose to offer,
      and charge a fee for, acceptance of support, warranty, indemnity,
      or other liability obligations and/or rights consistent with this
      License. However, in accepting such obligations, You may act only
      on Your own behalf and on Your sole responsibility, not on behalf
      of any other Contributor, and only if You agree to indemnify,
      defend, and hold each Contributor harmless for any liability
      incurred by, or claims asserted against, such Contributor by reason
      of your accepting any such warranty or additional liability.

   END OF TERMS AND CONDITIONS


ISC license
-------------------------------------


Copyright Amazon.com, Inc. or its affiliates.

Permission to use, copy, modify, and/or distribute this software for any
purpose with or without fee is hereby granted, provided that the above
copyright notice and this permission notice appear in all copies.

THE SOFTWARE IS PROVIDED "AS IS" AND THE AUTHOR DISCLAIMS ALL WARRANTIES
WITH REGARD TO THIS SOFTWARE INCLUDING ALL IMPLIED WARRANTIES OF
MERCHANTABILITY AND FITNESS. IN NO EVENT SHALL THE AUTHOR BE LIABLE FOR
ANY SPECIAL, DIRECT, INDIRECT, OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES
WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS, WHETHER IN AN
ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION, ARISING OUT OF
OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THIS SOFTWARE.
````

### Text 101: Several licenses: Apache License 2.0, MIT License

Used by: chrono 0.4.45

````text
Rust-chrono is dual-licensed under The MIT License [1] and
Apache 2.0 License [2]. Copyright (c) 2014--2026, Kang Seonghoon and
contributors.

Nota Bene: This is same as the Rust Project's own license.


[1]: <http://opensource.org/licenses/MIT>, which is reproduced below:

~~~~
The MIT License (MIT)

Copyright (c) 2014, Kang Seonghoon.

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in
all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
THE SOFTWARE.
~~~~


[2]: <http://www.apache.org/licenses/LICENSE-2.0>, which is reproduced below:

~~~~
                              Apache License
                        Version 2.0, January 2004
                     http://www.apache.org/licenses/

TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION

1. Definitions.

   "License" shall mean the terms and conditions for use, reproduction,
   and distribution as defined by Sections 1 through 9 of this document.

   "Licensor" shall mean the copyright owner or entity authorized by
   the copyright owner that is granting the License.

   "Legal Entity" shall mean the union of the acting entity and all
   other entities that control, are controlled by, or are under common
   control with that entity. For the purposes of this definition,
   "control" means (i) the power, direct or indirect, to cause the
   direction or management of such entity, whether by contract or
   otherwise, or (ii) ownership of fifty percent (50%) or more of the
   outstanding shares, or (iii) beneficial ownership of such entity.

   "You" (or "Your") shall mean an individual or Legal Entity
   exercising permissions granted by this License.

   "Source" form shall mean the preferred form for making modifications,
   including but not limited to software source code, documentation
   source, and configuration files.

   "Object" form shall mean any form resulting from mechanical
   transformation or translation of a Source form, including but
   not limited to compiled object code, generated documentation,
   and conversions to other media types.

   "Work" shall mean the work of authorship, whether in Source or
   Object form, made available under the License, as indicated by a
   copyright notice that is included in or attached to the work
   (an example is provided in the Appendix below).

   "Derivative Works" shall mean any work, whether in Source or Object
   form, that is based on (or derived from) the Work and for which the
   editorial revisions, annotations, elaborations, or other modifications
   represent, as a whole, an original work of authorship. For the purposes
   of this License, Derivative Works shall not include works that remain
   separable from, or merely link (or bind by name) to the interfaces of,
   the Work and Derivative Works thereof.

   "Contribution" shall mean any work of authorship, including
   the original version of the Work and any modifications or additions
   to that Work or Derivative Works thereof, that is intentionally
   submitted to Licensor for inclusion in the Work by the copyright owner
   or by an individual or Legal Entity authorized to submit on behalf of
   the copyright owner. For the purposes of this definition, "submitted"
   means any form of electronic, verbal, or written communication sent
   to the Licensor or its representatives, including but not limited to
   communication on electronic mailing lists, source code control systems,
   and issue tracking systems that are managed by, or on behalf of, the
   Licensor for the purpose of discussing and improving the Work, but
   excluding communication that is conspicuously marked or otherwise
   designated in writing by the copyright owner as "Not a Contribution."

   "Contributor" shall mean Licensor and any individual or Legal Entity
   on behalf of whom a Contribution has been received by Licensor and
   subsequently incorporated within the Work.

2. Grant of Copyright License. Subject to the terms and conditions of
   this License, each Contributor hereby grants to You a perpetual,
   worldwide, non-exclusive, no-charge, royalty-free, irrevocable
   copyright license to reproduce, prepare Derivative Works of,
   publicly display, publicly perform, sublicense, and distribute the
   Work and such Derivative Works in Source or Object form.

3. Grant of Patent License. Subject to the terms and conditions of
   this License, each Contributor hereby grants to You a perpetual,
   worldwide, non-exclusive, no-charge, royalty-free, irrevocable
   (except as stated in this section) patent license to make, have made,
   use, offer to sell, sell, import, and otherwise transfer the Work,
   where such license applies only to those patent claims licensable
   by such Contributor that are necessarily infringed by their
   Contribution(s) alone or by combination of their Contribution(s)
   with the Work to which such Contribution(s) was submitted. If You
   institute patent litigation against any entity (including a
   cross-claim or counterclaim in a lawsuit) alleging that the Work
   or a Contribution incorporated within the Work constitutes direct
   or contributory patent infringement, then any patent licenses
   granted to You under this License for that Work shall terminate
   as of the date such litigation is filed.

4. Redistribution. You may reproduce and distribute copies of the
   Work or Derivative Works thereof in any medium, with or without
   modifications, and in Source or Object form, provided that You
   meet the following conditions:

   (a) You must give any other recipients of the Work or
       Derivative Works a copy of this License; and

   (b) You must cause any modified files to carry prominent notices
       stating that You changed the files; and

   (c) You must retain, in the Source form of any Derivative Works
       that You distribute, all copyright, patent, trademark, and
       attribution notices from the Source form of the Work,
       excluding those notices that do not pertain to any part of
       the Derivative Works; and

   (d) If the Work includes a "NOTICE" text file as part of its
       distribution, then any Derivative Works that You distribute must
       include a readable copy of the attribution notices contained
       within such NOTICE file, excluding those notices that do not
       pertain to any part of the Derivative Works, in at least one
       of the following places: within a NOTICE text file distributed
       as part of the Derivative Works; within the Source form or
       documentation, if provided along with the Derivative Works; or,
       within a display generated by the Derivative Works, if and
       wherever such third-party notices normally appear. The contents
       of the NOTICE file are for informational purposes only and
       do not modify the License. You may add Your own attribution
       notices within Derivative Works that You distribute, alongside
       or as an addendum to the NOTICE text from the Work, provided
       that such additional attribution notices cannot be construed
       as modifying the License.

   You may add Your own copyright statement to Your modifications and
   may provide additional or different license terms and conditions
   for use, reproduction, or distribution of Your modifications, or
   for any such Derivative Works as a whole, provided Your use,
   reproduction, and distribution of the Work otherwise complies with
   the conditions stated in this License.

5. Submission of Contributions. Unless You explicitly state otherwise,
   any Contribution intentionally submitted for inclusion in the Work
   by You to the Licensor shall be under the terms and conditions of
   this License, without any additional terms or conditions.
   Notwithstanding the above, nothing herein shall supersede or modify
   the terms of any separate license agreement you may have executed
   with Licensor regarding such Contributions.

6. Trademarks. This License does not grant permission to use the trade
   names, trademarks, service marks, or product names of the Licensor,
   except as required for reasonable and customary use in describing the
   origin of the Work and reproducing the content of the NOTICE file.

7. Disclaimer of Warranty. Unless required by applicable law or
   agreed to in writing, Licensor provides the Work (and each
   Contributor provides its Contributions) on an "AS IS" BASIS,
   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or
   implied, including, without limitation, any warranties or conditions
   of TITLE, NON-INFRINGEMENT, MERCHANTABILITY, or FITNESS FOR A
   PARTICULAR PURPOSE. You are solely responsible for determining the
   appropriateness of using or redistributing the Work and assume any
   risks associated with Your exercise of permissions under this License.

8. Limitation of Liability. In no event and under no legal theory,
   whether in tort (including negligence), contract, or otherwise,
   unless required by applicable law (such as deliberate and grossly
   negligent acts) or agreed to in writing, shall any Contributor be
   liable to You for damages, including any direct, indirect, special,
   incidental, or consequential damages of any character arising as a
   result of this License or out of the use or inability to use the
   Work (including but not limited to damages for loss of goodwill,
   work stoppage, computer failure or malfunction, or any and all
   other commercial damages or losses), even if such Contributor
   has been advised of the possibility of such damages.

9. Accepting Warranty or Additional Liability. While redistributing
   the Work or Derivative Works thereof, You may choose to offer,
   and charge a fee for, acceptance of support, warranty, indemnity,
   or other liability obligations and/or rights consistent with this
   License. However, in accepting such obligations, You may act only
   on Your own behalf and on Your sole responsibility, not on behalf
   of any other Contributor, and only if You agree to indemnify,
   defend, and hold each Contributor harmless for any liability
   incurred by, or claims asserted against, such Contributor by reason
   of your accepting any such warranty or additional liability.

END OF TERMS AND CONDITIONS

APPENDIX: How to apply the Apache License to your work.

   To apply the Apache License to your work, attach the following
   boilerplate notice, with the fields enclosed by brackets "[]"
   replaced with your own identifying information. (Don't include
   the brackets!)  The text should be enclosed in the appropriate
   comment syntax for the file format. We also recommend that a
   file or class name and description of purpose be included on the
   same "printed page" as the copyright notice for easier
   identification within third-party archives.

Copyright [yyyy] [name of copyright owner]

Licensed under the Apache License, Version 2.0 (the "License");
you may not use this file except in compliance with the License.
You may obtain a copy of the License at

	http://www.apache.org/licenses/LICENSE-2.0

Unless required by applicable law or agreed to in writing, software
distributed under the License is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the License for the specific language governing permissions and
limitations under the License.
~~~~
````

### Text 102: Several licenses: Apache License 2.0, MIT License

Used by: libm 0.2.16

````text
rust-lang/libm as a whole is available for use under the MIT license:

------------------------------------------------------------------------------
Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
------------------------------------------------------------------------------

As a contributor, you agree that your code can be used under either the MIT
license or the Apache-2.0 license:

------------------------------------------------------------------------------
                                 Apache License
                           Version 2.0, January 2004
                        http://www.apache.org/licenses/

   TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION

   1. Definitions.

      "License" shall mean the terms and conditions for use, reproduction,
      and distribution as defined by Sections 1 through 9 of this document.

      "Licensor" shall mean the copyright owner or entity authorized by
      the copyright owner that is granting the License.

      "Legal Entity" shall mean the union of the acting entity and all
      other entities that control, are controlled by, or are under common
      control with that entity. For the purposes of this definition,
      "control" means (i) the power, direct or indirect, to cause the
      direction or management of such entity, whether by contract or
      otherwise, or (ii) ownership of fifty percent (50%) or more of the
      outstanding shares, or (iii) beneficial ownership of such entity.

      "You" (or "Your") shall mean an individual or Legal Entity
      exercising permissions granted by this License.

      "Source" form shall mean the preferred form for making modifications,
      including but not limited to software source code, documentation
      source, and configuration files.

      "Object" form shall mean any form resulting from mechanical
      transformation or translation of a Source form, including but
      not limited to compiled object code, generated documentation,
      and conversions to other media types.

      "Work" shall mean the work of authorship, whether in Source or
      Object form, made available under the License, as indicated by a
      copyright notice that is included in or attached to the work
      (an example is provided in the Appendix below).

      "Derivative Works" shall mean any work, whether in Source or Object
      form, that is based on (or derived from) the Work and for which the
      editorial revisions, annotations, elaborations, or other modifications
      represent, as a whole, an original work of authorship. For the purposes
      of this License, Derivative Works shall not include works that remain
      separable from, or merely link (or bind by name) to the interfaces of,
      the Work and Derivative Works thereof.

      "Contribution" shall mean any work of authorship, including
      the original version of the Work and any modifications or additions
      to that Work or Derivative Works thereof, that is intentionally
      submitted to Licensor for inclusion in the Work by the copyright owner
      or by an individual or Legal Entity authorized to submit on behalf of
      the copyright owner. For the purposes of this definition, "submitted"
      means any form of electronic, verbal, or written communication sent
      to the Licensor or its representatives, including but not limited to
      communication on electronic mailing lists, source code control systems,
      and issue tracking systems that are managed by, or on behalf of, the
      Licensor for the purpose of discussing and improving the Work, but
      excluding communication that is conspicuously marked or otherwise
      designated in writing by the copyright owner as "Not a Contribution."

      "Contributor" shall mean Licensor and any individual or Legal Entity
      on behalf of whom a Contribution has been received by Licensor and
      subsequently incorporated within the Work.

   2. Grant of Copyright License. Subject to the terms and conditions of
      this License, each Contributor hereby grants to You a perpetual,
      worldwide, non-exclusive, no-charge, royalty-free, irrevocable
      copyright license to reproduce, prepare Derivative Works of,
      publicly display, publicly perform, sublicense, and distribute the
      Work and such Derivative Works in Source or Object form.

   3. Grant of Patent License. Subject to the terms and conditions of
      this License, each Contributor hereby grants to You a perpetual,
      worldwide, non-exclusive, no-charge, royalty-free, irrevocable
      (except as stated in this section) patent license to make, have made,
      use, offer to sell, sell, import, and otherwise transfer the Work,
      where such license applies only to those patent claims licensable
      by such Contributor that are necessarily infringed by their
      Contribution(s) alone or by combination of their Contribution(s)
      with the Work to which such Contribution(s) was submitted. If You
      institute patent litigation against any entity (including a
      cross-claim or counterclaim in a lawsuit) alleging that the Work
      or a Contribution incorporated within the Work constitutes direct
      or contributory patent infringement, then any patent licenses
      granted to You under this License for that Work shall terminate
      as of the date such litigation is filed.

   4. Redistribution. You may reproduce and distribute copies of the
      Work or Derivative Works thereof in any medium, with or without
      modifications, and in Source or Object form, provided that You
      meet the following conditions:

      (a) You must give any other recipients of the Work or
          Derivative Works a copy of this License; and

      (b) You must cause any modified files to carry prominent notices
          stating that You changed the files; and

      (c) You must retain, in the Source form of any Derivative Works
          that You distribute, all copyright, patent, trademark, and
          attribution notices from the Source form of the Work,
          excluding those notices that do not pertain to any part of
          the Derivative Works; and

      (d) If the Work includes a "NOTICE" text file as part of its
          distribution, then any Derivative Works that You distribute must
          include a readable copy of the attribution notices contained
          within such NOTICE file, excluding those notices that do not
          pertain to any part of the Derivative Works, in at least one
          of the following places: within a NOTICE text file distributed
          as part of the Derivative Works; within the Source form or
          documentation, if provided along with the Derivative Works; or,
          within a display generated by the Derivative Works, if and
          wherever such third-party notices normally appear. The contents
          of the NOTICE file are for informational purposes only and
          do not modify the License. You may add Your own attribution
          notices within Derivative Works that You distribute, alongside
          or as an addendum to the NOTICE text from the Work, provided
          that such additional attribution notices cannot be construed
          as modifying the License.

      You may add Your own copyright statement to Your modifications and
      may provide additional or different license terms and conditions
      for use, reproduction, or distribution of Your modifications, or
      for any such Derivative Works as a whole, provided Your use,
      reproduction, and distribution of the Work otherwise complies with
      the conditions stated in this License.

   5. Submission of Contributions. Unless You explicitly state otherwise,
      any Contribution intentionally submitted for inclusion in the Work
      by You to the Licensor shall be under the terms and conditions of
      this License, without any additional terms or conditions.
      Notwithstanding the above, nothing herein shall supersede or modify
      the terms of any separate license agreement you may have executed
      with Licensor regarding such Contributions.

   6. Trademarks. This License does not grant permission to use the trade
      names, trademarks, service marks, or product names of the Licensor,
      except as required for reasonable and customary use in describing the
      origin of the Work and reproducing the content of the NOTICE file.

   7. Disclaimer of Warranty. Unless required by applicable law or
      agreed to in writing, Licensor provides the Work (and each
      Contributor provides its Contributions) on an "AS IS" BASIS,
      WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or
      implied, including, without limitation, any warranties or conditions
      of TITLE, NON-INFRINGEMENT, MERCHANTABILITY, or FITNESS FOR A
      PARTICULAR PURPOSE. You are solely responsible for determining the
      appropriateness of using or redistributing the Work and assume any
      risks associated with Your exercise of permissions under this License.

   8. Limitation of Liability. In no event and under no legal theory,
      whether in tort (including negligence), contract, or otherwise,
      unless required by applicable law (such as deliberate and grossly
      negligent acts) or agreed to in writing, shall any Contributor be
      liable to You for damages, including any direct, indirect, special,
      incidental, or consequential damages of any character arising as a
      result of this License or out of the use or inability to use the
      Work (including but not limited to damages for loss of goodwill,
      work stoppage, computer failure or malfunction, or any and all
      other commercial damages or losses), even if such Contributor
      has been advised of the possibility of such damages.

   9. Accepting Warranty or Additional Liability. While redistributing
      the Work or Derivative Works thereof, You may choose to offer,
      and charge a fee for, acceptance of support, warranty, indemnity,
      or other liability obligations and/or rights consistent with this
      License. However, in accepting such obligations, You may act only
      on Your own behalf and on Your sole responsibility, not on behalf
      of any other Contributor, and only if You agree to indemnify,
      defend, and hold each Contributor harmless for any liability
      incurred by, or claims asserted against, such Contributor by reason
      of your accepting any such warranty or additional liability.

   END OF TERMS AND CONDITIONS

   APPENDIX: How to apply the Apache License to your work.

      To apply the Apache License to your work, attach the following
      boilerplate notice, with the fields enclosed by brackets "[]"
      replaced with your own identifying information. (Don't include
      the brackets!)  The text should be enclosed in the appropriate
      comment syntax for the file format. We also recommend that a
      file or class name and description of purpose be included on the
      same "printed page" as the copyright notice for easier
      identification within third-party archives.

   Licensed under the Apache License, Version 2.0 (the "License");
   you may not use this file except in compliance with the License.
   You may obtain a copy of the License at

       http://www.apache.org/licenses/LICENSE-2.0

   Unless required by applicable law or agreed to in writing, software
   distributed under the License is distributed on an "AS IS" BASIS,
   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
   See the License for the specific language governing permissions and
   limitations under the License.
------------------------------------------------------------------------------

This Rust library contains the following copyrights:

    Copyright (c) 2018 Jorge Aparicio

Portions of this software are derived from third-party works licensed under
terms compatible with the above MIT license:

* musl libc https://www.musl-libc.org/. This library contains the following
  copyright:

      Copyright © 2005-2020 Rich Felker, et al.

* The CORE-MATH project https://core-math.gitlabpages.inria.fr/. CORE-MATH
  routines are available under the MIT license on a per-file basis.

The musl libc COPYRIGHT file also includes the following notice relevant to
math portions of the library:

------------------------------------------------------------------------------
Much of the math library code (src/math/* and src/complex/*) is
Copyright © 1993,2004 Sun Microsystems or
Copyright © 2003-2011 David Schultz or
Copyright © 2003-2009 Steven G. Kargl or
Copyright © 2003-2009 Bruce D. Evans or
Copyright © 2008 Stephen L. Moshier or
Copyright © 2017-2018 Arm Limited
and labelled as such in comments in the individual source files. All
have been licensed under extremely permissive terms.
------------------------------------------------------------------------------

Copyright notices are retained in src/* files where relevant.
````

### Text 103: Several licenses: Apache License 2.0, MIT License

Used by: rmcp 3.11.0

````text
The MCP project is undergoing a licensing transition from the MIT License to the Apache License, Version 2.0 ("Apache-2.0"). All new code and specification contributions to the project are licensed under Apache-2.0. Documentation contributions (excluding specifications) are licensed under CC-BY-4.0.

Contributions for which relicensing consent has been obtained are licensed under Apache-2.0. Contributions made by authors who originally licensed their work under the MIT License and who have not yet granted explicit permission to relicense remain licensed under the MIT License.

No rights beyond those granted by the applicable original license are conveyed for such contributions.

---

                                 Apache License
                           Version 2.0, January 2004
                        http://www.apache.org/licenses/

   TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION

   1. Definitions.

      "License" shall mean the terms and conditions for use, reproduction,
      and distribution as defined by Sections 1 through 9 of this document.

      "Licensor" shall mean the copyright owner or entity authorized by
      the copyright owner that is granting the License.

      "Legal Entity" shall mean the union of the acting entity and all
      other entities that control, are controlled by, or are under common
      control with that entity. For the purposes of this definition,
      "control" means (i) the power, direct or indirect, to cause the
      direction or management of such entity, whether by contract or
      otherwise, or (ii) ownership of fifty percent (50%) or more of the
      outstanding shares, or (iii) beneficial ownership of such entity.

      "You" (or "Your") shall mean an individual or Legal Entity
      exercising permissions granted by this License.

      "Source" form shall mean the preferred form for making modifications,
      including but not limited to software source code, documentation
      source, and configuration files.

      "Object" form shall mean any form resulting from mechanical
      transformation or translation of a Source form, including but
      not limited to compiled object code, generated documentation,
      and conversions to other media types.

      "Work" shall mean the work of authorship, whether in Source or
      Object form, made available under the License, as indicated by a
      copyright notice that is included in or attached to the work
      (an example is provided in the Appendix below).

      "Derivative Works" shall mean any work, whether in Source or Object
      form, that is based on (or derived from) the Work and for which the
      editorial revisions, annotations, elaborations, or other modifications
      represent, as a whole, an original work of authorship. For the purposes
      of this License, Derivative Works shall not include works that remain
      separable from, or merely link (or bind by name) to the interfaces of,
      the Work and Derivative Works thereof.

      "Contribution" shall mean any work of authorship, including
      the original version of the Work and any modifications or additions
      to that Work or Derivative Works thereof, that is intentionally
      submitted to the Licensor for inclusion in the Work by the copyright
      owner or by an individual or Legal Entity authorized to submit on behalf
      of the copyright owner. For the purposes of this definition, "submitted"
      means any form of electronic, verbal, or written communication sent
      to the Licensor or its representatives, including but not limited to
      communication on electronic mailing lists, source code control systems,
      and issue tracking systems that are managed by, or on behalf of, the
      Licensor for the purpose of discussing and improving the Work, but
      excluding communication that is conspicuously marked or otherwise
      designated in writing by the copyright owner as "Not a Contribution."

      "Contributor" shall mean Licensor and any individual or Legal Entity
      on behalf of whom a Contribution has been received by Licensor and
      subsequently incorporated within the Work.

   2. Grant of Copyright License. Subject to the terms and conditions of
      this License, each Contributor hereby grants to You a perpetual,
      worldwide, non-exclusive, no-charge, royalty-free, irrevocable
      copyright license to reproduce, prepare Derivative Works of,
      publicly display, publicly perform, sublicense, and distribute the
      Work and such Derivative Works in Source or Object form.

   3. Grant of Patent License. Subject to the terms and conditions of
      this License, each Contributor hereby grants to You a perpetual,
      worldwide, non-exclusive, no-charge, royalty-free, irrevocable
      (except as stated in this section) patent license to make, have made,
      use, offer to sell, sell, import, and otherwise transfer the Work,
      where such license applies only to those patent claims licensable
      by such Contributor that are necessarily infringed by their
      Contribution(s) alone or by combination of their Contribution(s)
      with the Work to which such Contribution(s) was submitted. If You
      institute patent litigation against any entity (including a
      cross-claim or counterclaim in a lawsuit) alleging that the Work
      or a Contribution incorporated within the Work constitutes direct
      or contributory patent infringement, then any patent licenses
      granted to You under this License for that Work shall terminate
      as of the date such litigation is filed.

   4. Redistribution. You may reproduce and distribute copies of the
      Work or Derivative Works thereof in any medium, with or without
      modifications, and in Source or Object form, provided that You
      meet the following conditions:

      (a) You must give any other recipients of the Work or
          Derivative Works a copy of this License; and

      (b) You must cause any modified files to carry prominent notices
          stating that You changed the files; and

      (c) You must retain, in the Source form of any Derivative Works
          that You distribute, all copyright, patent, trademark, and
          attribution notices from the Source form of the Work,
          excluding those notices that do not pertain to any part of
          the Derivative Works; and

      (d) If the Work includes a "NOTICE" text file as part of its
          distribution, then any Derivative Works that You distribute must
          include a readable copy of the attribution notices contained
          within such NOTICE file, excluding those notices that do not
          pertain to any part of the Derivative Works, in at least one
          of the following places: within a NOTICE text file distributed
          as part of the Derivative Works; within the Source form or
          documentation, if provided along with the Derivative Works; or,
          within a display generated by the Derivative Works, if and
          wherever such third-party notices normally appear. The contents
          of the NOTICE file are for informational purposes only and
          do not modify the License. You may add Your own attribution
          notices within Derivative Works that You distribute, alongside
          or as an addendum to the NOTICE text from the Work, provided
          that such additional attribution notices cannot be construed
          as modifying the License.

      You may add Your own copyright statement to Your modifications and
      may provide additional or different license terms and conditions
      for use, reproduction, or distribution of Your modifications, or
      for any such Derivative Works as a whole, provided Your use,
      reproduction, and distribution of the Work otherwise complies with
      the conditions stated in this License.

   5. Submission of Contributions. Unless You explicitly state otherwise,
      any Contribution intentionally submitted for inclusion in the Work
      by You to the Licensor shall be under the terms and conditions of
      this License, without any additional terms or conditions.
      Notwithstanding the above, nothing herein shall supersede or modify
      the terms of any separate license agreement you may have executed
      with Licensor regarding such Contributions.

   6. Trademarks. This License does not grant permission to use the trade
      names, trademarks, service marks, or product names of the Licensor,
      except as required for reasonable and customary use in describing the
      origin of the Work and reproducing the content of the NOTICE file.

   7. Disclaimer of Warranty. Unless required by applicable law or
      agreed to in writing, Licensor provides the Work (and each
      Contributor provides its Contributions) on an "AS IS" BASIS,
      WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or
      implied, including, without limitation, any warranties or conditions
      of TITLE, NON-INFRINGEMENT, MERCHANTABILITY, or FITNESS FOR A
      PARTICULAR PURPOSE. You are solely responsible for determining the
      appropriateness of using or redistributing the Work and assume any
      risks associated with Your exercise of permissions under this License.

   8. Limitation of Liability. In no event and under no legal theory,
      whether in tort (including negligence), contract, or otherwise,
      unless required by applicable law (such as deliberate and grossly
      negligent acts) or agreed to in writing, shall any Contributor be
      liable to You for damages, including any direct, indirect, special,
      incidental, or consequential damages of any character arising as a
      result of this License or out of the use or inability to use the
      Work (including but not limited to damages for loss of goodwill,
      work stoppage, computer failure or malfunction, or any and all
      other commercial damages or losses), even if such Contributor
      has been advised of the possibility of such damages.

   9. Accepting Warranty or Additional Liability. While redistributing
      the Work or Derivative Works thereof, You may choose to offer,
      and charge a fee for, acceptance of support, warranty, indemnity,
      or other liability obligations and/or rights consistent with this
      License. However, in accepting such obligations, You may act only
      on Your own behalf and on Your sole responsibility, not on behalf
      of any other Contributor, and only if You agree to indemnify,
      defend, and hold each Contributor harmless for any liability
      incurred by, or claims asserted against, such Contributor by reason
      of your accepting any such warranty or additional liability.

   END OF TERMS AND CONDITIONS

---

MIT License

Copyright (c) 2024-2025 Model Context Protocol a Series of LF Projects, LLC.

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.

---

Creative Commons Attribution 4.0 International (CC-BY-4.0)

Documentation in this project (excluding specifications) is licensed under
CC-BY-4.0. See https://creativecommons.org/licenses/by/4.0/legalcode for
the full license text.
````

### Text 104: Several licenses: BSD 3-Clause License, MIT License

Used by: nsh-platform-web 0.6.1

````text
base64-js 1.5.1
The MIT License (MIT)

Copyright (c) 2014 Jameson Little

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in
all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
THE SOFTWARE.


ieee754 1.2.1
Copyright 2008 Fair Oaks Labs, Inc.

Redistribution and use in source and binary forms, with or without modification, are permitted provided that the following conditions are met:

1. Redistributions of source code must retain the above copyright notice, this list of conditions and the following disclaimer.

2. Redistributions in binary form must reproduce the above copyright notice, this list of conditions and the following disclaimer in the documentation and/or other materials provided with the distribution.

3. Neither the name of the copyright holder nor the names of its contributors may be used to endorse or promote products derived from this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.


buffer 6.0.3
The MIT License (MIT)

Copyright (c) Feross Aboukhadijeh, and other contributors.

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in
all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
THE SOFTWARE.
````

### Text 105: Several licenses: BSD 3-Clause License, MIT License

Used by: nsh-platform-web 0.6.1

````text
base64-js 1.5.1
The MIT License (MIT)

Copyright (c) 2014 Jameson Little

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in
all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
THE SOFTWARE.


ieee754 1.2.1
Copyright 2008 Fair Oaks Labs, Inc.

Redistribution and use in source and binary forms, with or without modification, are permitted provided that the following conditions are met:

1. Redistributions of source code must retain the above copyright notice, this list of conditions and the following disclaimer.

2. Redistributions in binary form must reproduce the above copyright notice, this list of conditions and the following disclaimer in the documentation and/or other materials provided with the distribution.

3. Neither the name of the copyright holder nor the names of its contributors may be used to endorse or promote products derived from this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.


buffer 6.0.3
The MIT License (MIT)

Copyright (c) Feross Aboukhadijeh, and other contributors.

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in
all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
THE SOFTWARE.


path-browserify 1.0.1
MIT License

Copyright (c) 2013 James Halliday

Permission is hereby granted, free of charge, to any person obtaining a copy of
this software and associated documentation files (the "Software"), to deal in
the Software without restriction, including without limitation the rights to
use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of
the Software, and to permit persons to whom the Software is furnished to do so,
subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS
FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR
COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER
IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN
CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
````

### Text 106: Several licenses: ISC License, MIT License

Used by: Lucide (icons)

````text
ISC License

Copyright (c) 2026 Lucide Icons and Contributors

Permission to use, copy, modify, and/or distribute this software for any
purpose with or without fee is hereby granted, provided that the above
copyright notice and this permission notice appear in all copies.

THE SOFTWARE IS PROVIDED "AS IS" AND THE AUTHOR DISCLAIMS ALL WARRANTIES
WITH REGARD TO THIS SOFTWARE INCLUDING ALL IMPLIED WARRANTIES OF
MERCHANTABILITY AND FITNESS. IN NO EVENT SHALL THE AUTHOR BE LIABLE FOR
ANY SPECIAL, DIRECT, INDIRECT, OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES
WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS, WHETHER IN AN
ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION, ARISING OUT OF
OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THIS SOFTWARE.

---

The following Lucide icons are derived from the Feather project:

airplay, alert-circle, alert-octagon, alert-triangle, aperture, arrow-down-circle, arrow-down-left, arrow-down-right, arrow-down, arrow-left-circle, arrow-left, arrow-right-circle, arrow-right, arrow-up-circle, arrow-up-left, arrow-up-right, arrow-up, at-sign, calendar, cast, check, chevron-down, chevron-left, chevron-right, chevron-up, chevrons-down, chevrons-left, chevrons-right, chevrons-up, circle, clipboard, clock, code, columns, command, compass, corner-down-left, corner-down-right, corner-left-down, corner-left-up, corner-right-down, corner-right-up, corner-up-left, corner-up-right, crosshair, database, divide-circle, divide-square, dollar-sign, download, external-link, feather, frown, hash, headphones, help-circle, info, italic, key, layout, life-buoy, link-2, link, loader, lock, log-in, log-out, maximize, meh, minimize, minimize-2, minus-circle, minus-square, minus, monitor, moon, more-horizontal, more-vertical, move, music, navigation-2, navigation, octagon, pause-circle, percent, plus-circle, plus-square, plus, power, radio, rss, search, server, share, shopping-bag, sidebar, smartphone, smile, square, table-2, tablet, target, terminal, trash-2, trash, triangle, tv, type, upload, x-circle, x-octagon, x-square, x, zoom-in, zoom-out

The MIT License (MIT) (for the icons listed above)

Copyright (c) 2013-present Cole Bemis

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
````

### Text 107: Several licenses: Unicode License v3, MIT License

Used by: nsh-base 0.6.1

````text
emoji.tsv is generated from emojibase-data (https://github.com/milesj/emojibase),
whose names and keywords come from the Unicode Common Locale Data Repository.

=== emojibase-data ===

MIT License

Copyright (c) 2017-2019 Miles Johnson

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.

=== Unicode CLDR ===

UNICODE LICENSE V3

COPYRIGHT AND PERMISSION NOTICE

Copyright © 1991-2026 Unicode, Inc.

NOTICE TO USER: Carefully read the following legal agreement. BY
DOWNLOADING, INSTALLING, COPYING OR OTHERWISE USING DATA FILES, AND/OR
SOFTWARE, YOU UNEQUIVOCALLY ACCEPT, AND AGREE TO BE BOUND BY, ALL OF THE
TERMS AND CONDITIONS OF THIS AGREEMENT. IF YOU DO NOT AGREE, DO NOT
DOWNLOAD, INSTALL, COPY, DISTRIBUTE OR USE THE DATA FILES OR SOFTWARE.

Permission is hereby granted, free of charge, to any person obtaining a
copy of data files and any associated documentation (the "Data Files") or
software and any associated documentation (the "Software") to deal in the
Data Files or Software without restriction, including without limitation
the rights to use, copy, modify, merge, publish, distribute, and/or sell
copies of the Data Files or Software, and to permit persons to whom the
Data Files or Software are furnished to do so, provided that either (a)
this copyright and permission notice appear with all copies of the Data
Files or Software, or (b) this copyright and permission notice appear in
associated Documentation.

THE DATA FILES AND SOFTWARE ARE PROVIDED "AS IS", WITHOUT WARRANTY OF ANY
KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT OF
THIRD PARTY RIGHTS.

IN NO EVENT SHALL THE COPYRIGHT HOLDER OR HOLDERS INCLUDED IN THIS NOTICE
BE LIABLE FOR ANY CLAIM, OR ANY SPECIAL INDIRECT OR CONSEQUENTIAL DAMAGES,
OR ANY DAMAGES WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS,
WHETHER IN AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION,
ARISING OUT OF OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THE DATA
FILES OR SOFTWARE.

Except as contained in this notice, the name of a copyright holder shall
not be used in advertising or otherwise to promote the sale, use or other
dealings in these Data Files or Software without prior written
authorization of the copyright holder.
````

### Text 108: The Unlicense

Used by: aho-corasick 1.1.5, byteorder 1.5.0, byteorder-lite 0.1.0, csv 1.4.0, csv-core 0.1.13, globset 0.4.21, jiff 1.0.2, jiff-core 1.0.1, memchr 2.8.3, same-file 1.0.6, walkdir 2.5.0, winapi-util 0.1.11

````text
This is free and unencumbered software released into the public domain.

Anyone is free to copy, modify, publish, use, compile, sell, or
distribute this software, either in source code form or as a compiled
binary, for any purpose, commercial or non-commercial, and by any
means.

In jurisdictions that recognize copyright laws, the author or authors
of this software dedicate any and all copyright interest in the
software to the public domain. We make this dedication for the benefit
of the public at large and to the detriment of our heirs and
successors. We intend this dedication to be an overt act of
relinquishment in perpetuity of all present and future rights to this
software under copyright law.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.
IN NO EVENT SHALL THE AUTHORS BE LIABLE FOR ANY CLAIM, DAMAGES OR
OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE,
ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR
OTHER DEALINGS IN THE SOFTWARE.

For more information, please refer to <http://unlicense.org/>
````

### Text 109: Unicode License v3

Used by: icu\_collections 2.4.0, icu\_locale\_core 2.4.0, icu\_normalizer 2.4.0, icu\_normalizer\_data 2.4.0, icu\_properties 2.4.0, icu\_properties\_data 2.4.0, icu\_provider 2.4.0, litemap 0.8.3, potential\_utf 0.1.6, tinystr 0.8.5, writeable 0.6.4, yoke 0.8.4, zerofrom 0.1.8, zerotrie 0.2.5, zerovec 0.11.9

````text
UNICODE LICENSE V3

COPYRIGHT AND PERMISSION NOTICE

NOTICE TO USER: Carefully read the following legal agreement. BY
DOWNLOADING, INSTALLING, COPYING OR OTHERWISE USING DATA FILES, AND/OR
SOFTWARE, YOU UNEQUIVOCALLY ACCEPT, AND AGREE TO BE BOUND BY, ALL OF THE
TERMS AND CONDITIONS OF THIS AGREEMENT. IF YOU DO NOT AGREE, DO NOT
DOWNLOAD, INSTALL, COPY, DISTRIBUTE OR USE THE DATA FILES OR SOFTWARE.

Permission is hereby granted, free of charge, to any person obtaining a
copy of data files and any associated documentation (the "Data Files") or
software and any associated documentation (the "Software") to deal in the
Data Files or Software without restriction, including without limitation
the rights to use, copy, modify, merge, publish, distribute, and/or sell
copies of the Data Files or Software, and to permit persons to whom the
Data Files or Software are furnished to do so, provided that either (a)
this copyright and permission notice appear with all copies of the Data
Files or Software, or (b) this copyright and permission notice appear in
associated Documentation.

THE DATA FILES AND SOFTWARE ARE PROVIDED "AS IS", WITHOUT WARRANTY OF ANY
KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT OF
THIRD PARTY RIGHTS.

IN NO EVENT SHALL THE COPYRIGHT HOLDER OR HOLDERS INCLUDED IN THIS NOTICE
BE LIABLE FOR ANY CLAIM, OR ANY SPECIAL INDIRECT OR CONSEQUENTIAL DAMAGES,
OR ANY DAMAGES WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS,
WHETHER IN AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION,
ARISING OUT OF OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THE DATA
FILES OR SOFTWARE.

Except as contained in this notice, the name of a copyright holder shall
not be used in advertising or otherwise to promote the sale, use or other
dealings in these Data Files or Software without prior written
authorization of the copyright holder.

SPDX-License-Identifier: Unicode-3.0

—

Portions of ICU4X may have been adapted from ICU4C and/or ICU4J.
ICU 1.8.1 to ICU 57.1 © 1995-2016 International Business Machines Corporation and others.
````

### Text 110: Unicode License v3

Used by: regex-syntax 0.8.11

````text
UNICODE, INC. LICENSE AGREEMENT - DATA FILES AND SOFTWARE

Unicode Data Files include all data files under the directories
http://www.unicode.org/Public/, http://www.unicode.org/reports/,
http://www.unicode.org/cldr/data/, http://source.icu-project.org/repos/icu/, and
http://www.unicode.org/utility/trac/browser/.

Unicode Data Files do not include PDF online code charts under the
directory http://www.unicode.org/Public/.

Software includes any source code published in the Unicode Standard
or under the directories
http://www.unicode.org/Public/, http://www.unicode.org/reports/,
http://www.unicode.org/cldr/data/, http://source.icu-project.org/repos/icu/, and
http://www.unicode.org/utility/trac/browser/.

NOTICE TO USER: Carefully read the following legal agreement.
BY DOWNLOADING, INSTALLING, COPYING OR OTHERWISE USING UNICODE INC.'S
DATA FILES ("DATA FILES"), AND/OR SOFTWARE ("SOFTWARE"),
YOU UNEQUIVOCALLY ACCEPT, AND AGREE TO BE BOUND BY, ALL OF THE
TERMS AND CONDITIONS OF THIS AGREEMENT.
IF YOU DO NOT AGREE, DO NOT DOWNLOAD, INSTALL, COPY, DISTRIBUTE OR USE
THE DATA FILES OR SOFTWARE.

COPYRIGHT AND PERMISSION NOTICE

Copyright © 1991-2018 Unicode, Inc. All rights reserved.
Distributed under the Terms of Use in http://www.unicode.org/copyright.html.

Permission is hereby granted, free of charge, to any person obtaining
a copy of the Unicode data files and any associated documentation
(the "Data Files") or Unicode software and any associated documentation
(the "Software") to deal in the Data Files or Software
without restriction, including without limitation the rights to use,
copy, modify, merge, publish, distribute, and/or sell copies of
the Data Files or Software, and to permit persons to whom the Data Files
or Software are furnished to do so, provided that either
(a) this copyright and permission notice appear with all copies
of the Data Files or Software, or
(b) this copyright and permission notice appear in associated
Documentation.

THE DATA FILES AND SOFTWARE ARE PROVIDED "AS IS", WITHOUT WARRANTY OF
ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE
WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
NONINFRINGEMENT OF THIRD PARTY RIGHTS.
IN NO EVENT SHALL THE COPYRIGHT HOLDER OR HOLDERS INCLUDED IN THIS
NOTICE BE LIABLE FOR ANY CLAIM, OR ANY SPECIAL INDIRECT OR CONSEQUENTIAL
DAMAGES, OR ANY DAMAGES WHATSOEVER RESULTING FROM LOSS OF USE,
DATA OR PROFITS, WHETHER IN AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER
TORTIOUS ACTION, ARISING OUT OF OR IN CONNECTION WITH THE USE OR
PERFORMANCE OF THE DATA FILES OR SOFTWARE.

Except as contained in this notice, the name of a copyright holder
shall not be used in advertising or otherwise to promote the sale,
use or other dealings in these Data Files or Software without prior
written authorization of the copyright holder.
````

### Text 111: Unicode License v3

Used by: unicode-ident 1.0.27, unicode-normalization 0.1.26, unicode-properties 0.1.5, Rust standard library

````text
UNICODE LICENSE V3

COPYRIGHT AND PERMISSION NOTICE

NOTICE TO USER: Carefully read the following legal agreement. BY
DOWNLOADING, INSTALLING, COPYING OR OTHERWISE USING DATA FILES, AND/OR
SOFTWARE, YOU UNEQUIVOCALLY ACCEPT, AND AGREE TO BE BOUND BY, ALL OF THE
TERMS AND CONDITIONS OF THIS AGREEMENT. IF YOU DO NOT AGREE, DO NOT
DOWNLOAD, INSTALL, COPY, DISTRIBUTE OR USE THE DATA FILES OR SOFTWARE.

Permission is hereby granted, free of charge, to any person obtaining a
copy of data files and any associated documentation (the "Data Files") or
software and any associated documentation (the "Software") to deal in the
Data Files or Software without restriction, including without limitation
the rights to use, copy, modify, merge, publish, distribute, and/or sell
copies of the Data Files or Software, and to permit persons to whom the
Data Files or Software are furnished to do so, provided that either (a)
this copyright and permission notice appear with all copies of the Data
Files or Software, or (b) this copyright and permission notice appear in
associated Documentation.

THE DATA FILES AND SOFTWARE ARE PROVIDED "AS IS", WITHOUT WARRANTY OF ANY
KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT OF
THIRD PARTY RIGHTS.

IN NO EVENT SHALL THE COPYRIGHT HOLDER OR HOLDERS INCLUDED IN THIS NOTICE
BE LIABLE FOR ANY CLAIM, OR ANY SPECIAL INDIRECT OR CONSEQUENTIAL DAMAGES,
OR ANY DAMAGES WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS,
WHETHER IN AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION,
ARISING OUT OF OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THE DATA
FILES OR SOFTWARE.

Except as contained in this notice, the name of a copyright holder shall
not be used in advertising or otherwise to promote the sale, use or other
dealings in these Data Files or Software without prior written
authorization of the copyright holder.
````

### Text 112: zlib License

Used by: bytemuck 1.25.2, foldhash 0.1.5, foldhash 0.2.0, glow 0.17.0, miniz\_oxide 0.8.9, miniz\_oxide 0.9.1, raw-window-handle 0.6.2, slotmap 1.1.1, tinyvec 1.13.3, zlib-rs 0.6.8

````text
This software is provided 'as-is', without any express or implied warranty. In no event will the authors be held liable for any damages arising from the use of this software.

Permission is granted to anyone to use this software for any purpose, including commercial applications, and to alter it and redistribute it freely, subject to the following restrictions:

1. The origin of this software must not be misrepresented; you must not claim that you wrote the original software. If you use this software in a product, an acknowledgment in the product documentation would be appreciated but is not required.

2. Altered source versions must be plainly marked as such, and must not be misrepresented as being the original software.

3. This notice may not be removed or altered from any source distribution.
````

### Text 113: zlib License

Used by: zlib 1.3.1 (in the AppImage runtime)

````text
Copyright notice:

 (C) 1995-2022 Jean-loup Gailly and Mark Adler

  This software is provided 'as-is', without any express or implied
  warranty.  In no event will the authors be held liable for any damages
  arising from the use of this software.

  Permission is granted to anyone to use this software for any purpose,
  including commercial applications, and to alter it and redistribute it
  freely, subject to the following restrictions:

  1. The origin of this software must not be misrepresented; you must not
     claim that you wrote the original software. If you use this software
     in a product, an acknowledgment in the product documentation would be
     appreciated but is not required.
  2. Altered source versions must be plainly marked as such, and must not be
     misrepresented as being the original software.
  3. This notice may not be removed or altered from any source distribution.

  Jean-loup Gailly        Mark Adler
  jloup@gzip.org          madler@alumni.caltech.edu
````

### Text 114: zlib License

Used by: zune-core 0.5.3, zune-jpeg 0.5.15

````text
zlib License

(C) zune-image developers

This software is provided 'as-is', without any express or implied
warranty. In no event will the authors be held liable for any damages
arising from the use of this software.

Permission is granted to anyone to use this software for any purpose,
including commercial applications, and to alter it and redistribute it
freely, subject to the following restrictions:

1. The origin of this software must not be misrepresented; you must not
   claim that you wrote the original software. If you use this software
   in a product, an acknowledgment in the product documentation would be
   appreciated but is not required.
2. Altered source versions must be plainly marked as such, and must not be
   misrepresented as being the original software.
3. This notice may not be removed or altered from any source distribution.
````
