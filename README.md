# [fit2gpx-rs][fit2gpx-rs]: efficient fit to gpx converter

## Purpose

This is a simple cli tool and Rust library for converting `.fit` to `.gpx` files.
A **_significantly faster_** alternative to the great [**_fit2gpx_**](https://github.com/dodo-saba/fit2gpx) with the ability to add elevation data during conversion.

- [FIT](https://developer.garmin.com/fit/) is a GIS data file format used mainly by Garmin GPS sport devices and Garmin software
- [GPX](https://www.topografix.com/gpx.asp) is an XML based file format for storing GNSS tracks

## Why

I've written it, being fed up with managing python installations and waiting for conversion of a strava bulk export while creating awesome plots with [stravavis](https://github.com/marcusvolz/strava_py).

- it's one simple binary
- it's really fast
- it can add elevation data
- provides Rust library

## Installation

### download binary

1. Go to [releases](https://github.com/jarjk/fit2gpx-rs/releases/latest) and download the binary for your os and architecture.  
If one's not available, [file an issue](https://github.com/jarjk/fit2gpx-rs/issues/new) and [build from source](#building-from-source).
2. If on mac or linux: make it executable: `chmod +x $fit2gpx-binary`

You could use [eget](https://github.com/zyedidia/eget) or something similar as well: `eget jarjk/fit2gpx-rs`

**finally**: `./fit2gpx --help`

### building from source

1. have [Rust](https://rust-lang.org) installed
2. install
    - with `cargo` from [crates.io](https://crates.io): `cargo install fit2gpx`
    - with `cargo` from [source][fit2gpx-rs]: `cargo install --locked --git "https://github.com/jarjk/fit2gpx-rs"`
    - with `git` and `cargo`: cloning, then building from [source][fit2gpx-rs]:

```sh
git clone --depth 1 "https://github.com/jarjk/fit2gpx-rs"
cd fit2gpx-rs
cargo install --locked --path .
# without installing to ...cargo/bin/fit2gpx: cargo r (--release) -- -h
```

## Usage

### binary

see `fit2gpx --help`

let's say you want to convert `a_lovely_evening_walk.fit` to `a_lovely_evening_walk.gpx`
in that case, you'd do the following
`fit2gpx a_lovely_evening_walk.fit`
if you also want to add elevation data, as the `.fit` file didn't contain any, follow [these steps](#adding-elevation-data)

#### Adding elevation data

- first of all, have [DTM][dtm-wiki] data: `.hgt` files downloaded
  one great source is [Sonny's collection](https://sonny.4lima.de/), _it's only for Europe though_
- then unzip everything, place all of the `.hgt` files to a single directory
- set `$ELEV_DATA_DIR` to that very directory or pass `--elev-data-dir ~/my_elevation_data_dir`
- make sure that `elevation` feature is enabled, _it is by default_
- pass the `--add-elevation | -a` flag to `fit2gpx`

### library

short:

```rust
fit2gpx::Fit::file_to_gpx("walk.fit").unwrap();
```

see [docs](https://docs.rs/crate/fit2gpx) or [examples](https://github.com/jarjk/fit2gpx-rs/tree/main/examples) for more detailed usage

## Why might this one not be the right choice

[gpx][gpx-crate] lib doesn't support gpx extensions, so neither do we.
After [this issue](https://github.com/georust/gpx/issues/8) is resolved, this shall be as well soon.

### it doesn't support strava bulk-export stuff

- unzipping `.gz` files. **solution**: in your activities directory run `gzip -d *.gz`
- adding metadata to gpx files from the `activities.csv` file

## Contributing

See [CONTRIBUTING.md](./CONTRIBUTING.md)

## Direct dependencies

<!-- -   [coordinate-altitude](https://github.com/jarjk/coordinate-altitude) -->

- [fit_file](https://crates.io/crates/fit_file): reading .fit
- [gpx][gpx-crate]: writing .gpx
- [clap](https://crates.io/crates/clap): argument parsing
- [rayon](https://crates.io/crates/rayon): multi-threaded execution
- [srtm](https://github.com/jarjk/srtm_reader): reading elevation data from SRTM [DTM][dtm-wiki] files

[fit2gpx-rs]: https://github.com/jarjk/fit2gpx-rs
[gpx-crate]: https://crates.io/crates/gpx
[dtm-wiki]: https://en.wikipedia.org/wiki/Digital_elevation_model
