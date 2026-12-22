//! Rainmill Geo: generic geospatial primitives.
//!
//! Geometry storage, point-in-polygon resolution, distance and nearest-neighbour
//! queries, and GeoJSON exchange, over PostGIS. It is reusable by any spatial
//! domain (a store locator, delivery zones) and knows nothing about the place
//! tree; an app composes it with the Rainmill Location plugin by foreign key.
//!
//! Requires the `postgis` database capability, declared below and checked at
//! boot. Measurement/transform helpers and the "over your own column" form land
//! incrementally on top of this first query set (see [`store`]).

mod migrations;
mod schema;
pub mod store;

use laterite_core::{MigrationSet, Module, ModuleId};

/// This plugin's entry point. Every Laterite plugin exposes `module()`, so the
/// generated `plugins-manifest` collects it without naming the type.
pub fn module() -> Box<dyn Module> {
    Box::new(GeoModule)
}

/// The Rainmill Geo plugin.
pub struct GeoModule;

/// What `plugin.yaml` declares: the id, the name and what the plugin needs.
fn manifest() -> &'static laterite_core::manifest::Manifest {
    laterite_core::manifest!()
}

impl Module for GeoModule {
    fn id(&self) -> ModuleId {
        manifest().id()
    }

    fn manifest(&self) -> Option<&'static laterite_core::manifest::Manifest> {
        Some(manifest())
    }

    fn migrations(&self) -> MigrationSet {
        migrations::migrations()
    }
}
