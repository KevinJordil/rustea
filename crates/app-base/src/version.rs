use std::sync::OnceLock;

static BUILD_VERSION: OnceLock<&'static str> = OnceLock::new();

pub fn set_build_version(version: &'static str) {
    let _ = BUILD_VERSION.set(version);
}

pub fn build_version() -> &'static str {
    BUILD_VERSION.get().copied().unwrap_or("unknown")
}

static RELEASE_TAG: OnceLock<&'static str> = OnceLock::new();

pub fn set_release_tag(tag: &'static str) {
    let _ = RELEASE_TAG.set(tag);
}

/// Set only in builds of a `v*` tag, so local and deployed dev builds never pull a GitHub release.
pub fn release_tag() -> Option<&'static str> {
    RELEASE_TAG.get().copied()
}

static SHOWN_VERSION: OnceLock<&'static str> = OnceLock::new();

/// The package version the packaging scripts name (e.g. `0.10.1+kj.2`), set by the app at start.
pub fn set_shown_version(version: &'static str) {
    let _ = SHOWN_VERSION.set(version);
}

/// The version About and the version tooltip show: the package version, else the crate version.
pub fn shown_version() -> &'static str {
    SHOWN_VERSION
        .get()
        .copied()
        .unwrap_or(env!("CARGO_PKG_VERSION"))
}
