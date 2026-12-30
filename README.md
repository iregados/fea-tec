# FEA Tec

> Early development: code will change often and large refactors are expected at this stage.

Rust desktop app for 3D structural FEA. Build models from nodes, frames, and shells; assign properties and loads; solve load cases; inspect results in the same viewport.

![FEA Tec screenshot](screenshots/image.png)

## Run

```bash
cargo run
```

[src/main.rs](src/main.rs) launches the Iced UI with saved window layout. During analysis, the app spawns itself with `--solve` to run headless.

## Source modules

- [app](src/app/) — model, feature state, shortcuts, dialogs, project lifecycle; [model_ops](src/app/model_ops/) applies edits, [history](src/app/history/) handles undo/redo.
- [composition](src/composition/) — startup storage ([dependencies.rs](src/composition/dependencies.rs)) and UI state/callback wiring ([ui](src/composition/ui/)).
- [core](src/core/) — shared controls, theme, notifications, result-view state, and project JSON / HDF5 validation ([data](src/core/data/)).
- [eng](src/eng/) — cross-section properties ([section.rs](src/eng/section.rs)), sparse Cholesky FEM solver ([fem_solver](src/eng/fem_solver/)) using Timoshenko beam formulation and MITC3+/MITC4+ shells, and result post-processing ([post_processor](src/eng/post_processor/)).
- [features](src/features/) — independent UI features (`domain`, `data`, `view`) wired through [composition/ui](src/composition/ui/).
- [main_window](src/main_window/) — window layout, panel resizing, overlays, and layout persistence.
- [models](src/models/) — geometry, materials, sections, restraints, loads (`ProjectSnapshot`), selection, visibility, viewport, and result types.

## Features

**Window and navigation**
- [top_system_bar](src/features/top_system_bar/) — custom title bar, window menu, drag area, min/max/restore/close.
- [app_bar](src/features/app_bar/) — file commands, undo/redo, definition editors, analysis/result controls, camera tools (pan, orbit, zoom, reset, planes).
- [action_toolbar](src/features/action_toolbar/) — icon strip for Node, Frame, Shell, Move, Copy.
- [tree_panel](src/features/tree_panel/) — Model Tree for geometry, definitions, assignments, loads, and opening editors.

**Modeling and viewport**
- [cad_view](src/features/cad_view/) — 3D camera, pointer input, snapping, and wgpu rendering (geometry, labels, restraints, loads, selection, overlays).
- [viewport_display](src/features/viewport_display/) — visibility toggles for objects, labels, local axes, and load filters (case, type, direction).
- [selection](src/features/selection/) — tracks selected nodes, frames, and shells; window box (left-to-right) and crossing box (right-to-left).
- [properties_panel](src/features/properties_panel/) — tool creation inputs/defaults and grouped selection properties; commits as one `PropertyPatch`.
- [transform](src/features/transform/) — moves or copies selection by two points or X/Y/Z offsets; validates before commit.

**Model definitions**
- [material](src/features/material/) — named materials; validates unit weight, Young's modulus, Poisson's ratio; computes shear modulus.
- [frame_section](src/features/frame_section/) — rectangular and circular sections with preview, area, and moments of inertia.
- [shell_section](src/features/shell_section/) — named shell sections with validated thickness.
- [load](src/features/load/) — create, rename, delete load cases grouping nodal, frame, and shell loads.

**Project files and analysis**
- [project_file](src/features/project_file/) — background Open/Save/Save As; tracks path and prepares snapshots for analysis.
- [run_modal](src/features/run_modal/) — selects load cases, spawns solver process, verifies model, reports progress, writes HDF5.
- [run_report](src/features/run_report/) — solver progress UI (stage, model stats, elapsed and remaining time).
- [model_locker](src/features/model_locker/) — locks edits while matching results are attached; validates on open; unlock clears views and deletes output file.
- [output](src/features/output/) — selects solved load case and configures viewport result views:
  - [deformed_shape](src/features/output/deformed_shape/) — scaled nodal displacements on frames and shells.
  - [frame_diagram](src/features/output/frame_diagram/) — axial, shear, torsion, and bending diagrams along frames.
  - [shell_diagram](src/features/output/shell_diagram/) — shell force/moment color contours and legend range.

## Data flow

- **Edits:** properties save through `model_ops` and record in `history` for undo/redo.
- **Analysis:** model JSON (`bridge.json`) stays separate from HDF5 results (`bridge.h5`); solver verifies the saved snapshot and writes displacements, reactions, and shell resultants; reopening checks fingerprint, load cases, and dimensions before attaching results.

## Libraries

- `iced` — desktop UI framework, SVG rendering, and `wgpu`-backed 3D CAD viewport.
- `futures-signals` — reactive state signals (`Mutable`, `ReadOnlyMutable`) driving one-way UI updates.
- `faer` — sparse matrix storage and Cholesky factorization for the FEM solver.
- `spade` — constrained Delaunay triangulation for cross-section meshing.
- `hdf5-writer` / `hdf5-reader` — binary HDF5 I/O for analysis results (`.h5`).
- `serde` / `serde_json` — project model serialization (`.json`) and solver payloads.
- `rfd` — native OS Open and Save As file dialogs.
- `tempfile` — temporary files for safe solver job and output handling.
- `resvg`, `ico`, `winresource` (build) — rasterize the SVG app icon and embed it on Windows.
