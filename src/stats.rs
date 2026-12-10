use std::sync::atomic::AtomicUsize;

/// increment an atomic member
macro_rules! incr {
    ($($member:ident).+) => {
        incr!($($member).+, 1, std::sync::atomic::Ordering::Relaxed)
    };
    ($($member:ident).+, $amount:expr, $ordering:expr) => {
        {$($member).+.fetch_add($amount, $ordering);}
    };
}

/// load an atomic, relaxed
macro_rules! load_rex {
    ($($atom:ident).+) => {
        $($atom).+.load(std::sync::atomic::Ordering::Relaxed)
    };
}

#[derive(Default)]
pub struct Ignored {
    pub non_fit_ext: AtomicUsize,
    pub already_conv: AtomicUsize,
    pub empty_trk_seg: AtomicUsize,
}
impl Ignored {
    fn sum(&self) -> usize {
        load_rex!(self.non_fit_ext) + load_rex!(self.already_conv) + load_rex!(self.empty_trk_seg)
    }
}

#[cfg(feature = "elevation")]
#[derive(Default)]
pub struct Elev {
    // set only once => no atomic needed
    pub tiles_needed: usize,
    pub tiles_loaded: usize,
    pub fits_added: AtomicUsize,
}

#[cfg(feature = "elevation")]
impl Elev {
    /// needed tiles that couldn't be loaded
    pub fn not_found(&self) -> usize {
        self.tiles_needed.saturating_sub(self.tiles_loaded)
    }
}

#[derive(Default)]
pub struct ConvNumStats {
    /// num of received path as arg
    pub all: usize,
    /// didn't try to convert, because ...
    pub ignored: Ignored,
    pub errors: AtomicUsize,
    /// extra elev stats
    #[cfg(feature = "elevation")]
    pub elev: Elev,
}

macro_rules! receipt_ln {
    ($($arg:tt)*) => {{
        let w = 34; // magic label column width
        println!("{:.<w$}{:.>5}", $($arg)*)
    }};
}

impl ConvNumStats {
    // pub fn fit_by_ext(&self) -> usize {
    //     self.all.saturating_sub(load_rex!(self.ignored.non_fit_ext))
    // }

    pub fn tried_conv(&self) -> usize {
        self.all - self.ignored.sum()
    }
    pub fn success_conv(&self) -> usize {
        self.tried_conv() - load_rex!(self.errors)
    }

    pub fn disp(self) {
        println!();
        println!("            CONVERSION STATS");
        println!("            ================");
        println!();
        receipt_ln!("input files", self.all);
        println!();
        receipt_ln!("ignored", self.ignored.sum());
        receipt_ln!("  not .fit extension", load_rex!(self.ignored.non_fit_ext));
        receipt_ln!("  already converted", load_rex!(self.ignored.already_conv));
        receipt_ln!("  empty trkseg", load_rex!(self.ignored.empty_trk_seg));
        #[cfg(feature = "elevation")]
        {
            println!();
            receipt_ln!("elevation tiles needed", self.elev.tiles_needed);
            receipt_ln!("  not found", self.elev.not_found());
            receipt_ln!("  successfully loaded", self.elev.tiles_loaded);
        }
        println!();
        receipt_ln!("tried conversion", self.tried_conv());
        receipt_ln!("  errors", load_rex!(self.errors));
        #[cfg(feature = "elevation")]
        receipt_ln!(
            "  successfully added elevation",
            load_rex!(self.elev.fits_added)
        );
        receipt_ln!("  successfully converted", self.success_conv());
    }
}
