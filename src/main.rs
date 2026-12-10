use clap::Parser;
#[cfg(feature = "elevation")]
use fit2gpx::elevation::*;
use fit2gpx::{Res, fit::Fit};
use rayon::prelude::*;

mod args;
#[macro_use]
mod stats;

fn main() -> Res<()> {
    env_logger::init_from_env(env_logger::Env::default().default_filter_or("info"));
    let mut stats = stats::ConvNumStats::default();

    // collecting cli args
    let conf = args::Cli::parse();
    log::debug!("cli args: {conf:?}");
    log::info!("should overwrite existing gpx: {}", conf.force);

    stats.all = conf.files.len();

    // reading all .fit files into memory, considering whether it should be overwritten
    let all_fit = conf
        .files
        .par_iter()
        .filter(|f| {
            let is_fit = f.extension().is_some_and(|x| x == "fit");
            let converted = get_out_path(&conf, f).exists();
            if !is_fit {
                incr!(stats.ignored.non_fit_ext);
            } else if converted && !conf.force {
                incr!(stats.ignored.already_conv);
            }
            let remains = is_fit && (conf.force || !converted);
            if remains {
                log::debug!("loading {f:?} into memory");
            } else {
                log::warn!(
                    "ignoring {f:?}: extension is fit: {is_fit}, converted already: {converted}"
                );
            }
            remains
        })
        .flat_map(|f| {
            Fit::from_file(f).inspect_err(|e| {
                log::error!("read error: {e:?}");
                incr!(stats.errors);
            })
        })
        .collect::<Vec<_>>();

    if let Some(out_dir) = &conf.output
        && conf.files.len() > 1
    {
        // `output_p` is a (non-existent) directory in this case
        _ = std::fs::create_dir_all(out_dir)
            .inspect_err(|e| log::error!("creating output dir returned: {e:?}"));
    }

    #[cfg(feature = "elevation")]
    let all_elev_data = read_elev_data(&conf, &all_fit, &mut stats);

    // iterating over all .fit files that are in memory in parallel
    // adding elevation data if requested
    // converting to .gpx and writing it to disk
    let conv_res = all_fit.into_par_iter().try_for_each(|mut fit: Fit| {
        #[cfg(feature = "elevation")]
        if conf.add_elevation {
            log::debug!("adding elevation to {:?}", fit.file_name);
            match fit.add_elev_loaded(&all_elev_data, conf.force) {
                Ok(()) => incr!(stats.elev.fits_added),
                Err(e) => log::debug!("{e}"), // NOTE: we've already error-ed on tile load, this would be way too verbose
            }
        }
        log::debug!("converting {:?}", fit.file_name);
        if fit.track_segment.points.is_empty() {
            log::warn!("{:?}: empty trkseg, ignoring...", fit.file_name);
            incr!(stats.ignored.empty_trk_seg);
            Ok(())
        } else {
            let out_p = get_out_path(&conf, &fit.file_name);
            fit.save_to_gpx(out_p)
                .inspect_err(|e| {
                    log::error!("conversion error: {e:?}");
                    incr!(stats.errors);
                })
                .map_err(|_| "conversion error")
        }
    });
    // only stat if bulk conversion
    if stats.all > 1 {
        stats.disp();
    }

    Ok(conv_res?)
}

fn get_out_path(conf: &args::Cli, p: &std::path::Path) -> std::path::PathBuf {
    let p_gpx = p.with_extension("gpx");
    match &conf.output {
        Some(out_p) if conf.files.len() == 1 => out_p.clone(),
        // `output_p` is a directory in this case
        Some(dir) => dir.join(p_gpx.file_name().unwrap_or(std::ffi::OsStr::new("unknown"))),
        None => p_gpx,
    }
}

#[cfg(feature = "elevation")]
fn read_elev_data(
    conf: &args::Cli,
    all_fit: &Vec<Fit>,
    stats: &mut stats::ConvNumStats,
) -> ElevData {
    log::info!("should add elevation: {:?}", conf.add_elevation);
    if !conf.add_elevation {
        return HashMap::new();
    }
    log::info!("elevation data directory: {:?}", conf.elev_data_dir);

    // collecting all needed tiles' coordinates, if adding elevation
    let all_needed_tile_coords = if conf.add_elevation {
        log::info!("loading needed tiles' coordinates");
        let all = all_fit
            .par_iter()
            .flat_map(|fit| needed_tile_coords(&fit.track_segment.points))
            .collect::<BTreeSet<_>>();
        log::debug!("loaded these tiles: {all:?}");

        all
    } else {
        BTreeSet::new()
    };
    // reading all needed tiles to memory
    let all_needed_tiles = read_needed_tiles(&all_needed_tile_coords, &conf.elev_data_dir);
    stats.elev.tiles_needed = all_needed_tile_coords.len();
    stats.elev.tiles_loaded = all_needed_tiles.len();
    // merging coordinates and tiles into a `HashMap`
    index_tiles(all_needed_tiles)
}
