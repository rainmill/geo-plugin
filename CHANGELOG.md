# Changelog

Notable changes to `rainmill-geo`. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/); versions follow
[Semantic Versioning](https://semver.org/) as Cargo reads it: before 1.0 a minor
bump is breaking and a patch is additive.

## [Unreleased]

### Breaking

- Requires Laterite 0.13: the plugin declares itself in `plugin.yaml` and lists its versions in `updates/version.yaml`.

### Changed

- Requires Laterite 0.10.

## [0.1.0] - 2026-11-10

### Added

- First release. Spatial queries for Laterite: shapes and points, point-in-polygon, nearest and within-radius, area and distance, GeoJSON and WKT.
