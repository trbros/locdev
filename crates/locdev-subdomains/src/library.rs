//! The packages' code (`packages/subdomains`), copied into projects so they
//! need nothing from a registry and nothing from LocDev in production.

/// In every file: what tells LocDev's own files from the project's.
pub const MARKER: &str = "@locdev/subdomains";

macro_rules! js {
    ($name:literal) => {
        &[
            (
                concat!($name, ".mjs"),
                include_str!(concat!("../../../packages/subdomains/js/", $name, ".mjs")),
            ),
            (
                concat!($name, ".d.mts"),
                include_str!(concat!("../../../packages/subdomains/js/", $name, ".d.mts")),
            ),
        ]
    };
}

type Files = &'static [(&'static str, &'static str)];

pub const CORE: Files = js!("core");
pub const NEXT: Files = js!("next");
pub const SVELTEKIT: Files = js!("sveltekit");
pub const ASTRO: Files = js!("astro");
pub const VUE: Files = js!("vue");
pub const NUXT: Files = js!("nuxt");
pub const NODE: Files = js!("node");
pub const FETCH: Files = js!("fetch");
pub const PYTHON: Files = &[(
    "__init__.py",
    include_str!("../../../packages/subdomains/python/subdomains.py"),
)];
pub const PHP: Files = &[(
    "subdomains.php",
    include_str!("../../../packages/subdomains/php/subdomains.php"),
)];
