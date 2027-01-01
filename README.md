# FEA Tec

> Early development: code will change often and large refactors are expected at this stage.

FEA Tec is a Rust desktop app for 3D structural finite element analysis. Build models from nodes, frames, and shells, assign properties and loads, solve load cases, and inspect results in the same viewport.

![FEA Tec screenshot](screenshots/image.png)

## Run

```bash
cargo run
```

[src/main.rs](src/main.rs) launches the Iced UI with saved window layout. During analysis, the app spawns itself with `--solve` to run headless.

## Architecture

[App](src/app/application.rs) owns the live model, feature ViewModels and shared undo history. The UI reads from app state and sends typed messages back to the app. Follow these paths when adding or changing a feature.

```text
Render    app/state → composition/ui → feature views
Input     feature message → composition/ui → app/signals
Edit      app/signals/dispatch → app/actions → App::edit → edit/model_ops → core/domain
Commit    edit/model_ops → update app state and record one history entry
```

### Where code belongs

| Responsibility         | Location                                                                         | What belongs here                                                                                                                                                                                                  |
| ---------------------- | -------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Dependency injection   | [composition/dependencies.rs](src/composition/dependencies.rs)                   | Create shared services once at startup and inject them into their owners.                                                                                                                                          |
| UI wiring              | [composition/ui](src/composition/ui/)                                            | Supply each region with the values and callbacks it needs. Map feature messages to [Signal](src/app/signals/signal.rs).                                                                                            |
| Application state      | [app/state](src/app/state/)                                                      | Expose geometry, definitions, assignments, creation, selection and viewport state through [ModelState](src/app/state/model_state.rs). UI code reads through this layer, never directly from `models`.              |
| Reactivity             | [app/signals/dispatch](src/app/signals/dispatch/)                                | [App::update](src/app/signals/dispatch/update.rs) routes messages from the UI, [subscriptions](src/app/signals/subscriptions.rs) and background tasks. Handlers update drafts, call actions and present results.   |
| Application workflows  | [app/actions](src/app/actions/)                                                  | Share one method per operation across entry points. Gather inputs, check guards, prepare snapshots, start work and coordinate dependent changes.                                                                   |
| Layout and interaction | [main_window](src/main_window/) and [features](src/features/)                    | The window arranges panels and overlays and persists layout. Independent features render controls, keep local drafts and emit intents.                                                                             |
| Model operations       | [edit/model_ops](src/edit/model_ops/) and [edit/history.rs](src/edit/history.rs) | Call domain functions, apply changes and capture the values needed for undo and redo. Route UI requests for model validation and previews through edit as well.                                                    |
| Business logic         | [core/domain](src/core/domain/)                                                  | Define validation, queries, calculations and edit plans by subject. Search here first and reuse existing functions. UI components and ViewModels never call this layer directly.                                   |
| Data types             | [models](src/models/)                                                            | Define records, typed IDs, stores, snapshots and [result types](src/models/output/). Keep business rules and UI decisions out of these data holders.                                                               |
| Shared infrastructure  | [core](src/core/)                                                                | Keep project and result I/O in [data](src/core/data/), reusable widgets in [components](src/core/components/) and visual tokens in [theme](src/core/theme/).                                                       |
| Numerical analysis     | [eng](src/eng/)                                                                  | Compute [section properties](src/eng/section.rs), [solve](src/eng/fem_solver/) Timoshenko beams and MITC3+/MITC4+ shells using sparse Cholesky factorization, and [post-process results](src/eng/post_processor/). |

## Features

Features follow Model–View–Intent. Each feature communicates through the app shell and never imports another feature.

| Inside a feature     | Responsibility                                                                                                             |
| -------------------- | -------------------------------------------------------------------------------------------------------------------------- |
| `view/components/`   | Render supplied values and emit typed messages.                                                                            |
| `view/view_model.rs` | Hold plain local state such as drafts and feedback. Signal handlers drive transitions.                                     |
| `domain`             | Define feature-local interaction types or presentation helpers. Application rules stay in [core/domain](src/core/domain/). |
| `data`               | Handle feature-specific file formats and external access.                                                                  |

### Window and navigation

- [top_system_bar](src/features/top_system_bar/) — custom title bar, window menu, drag area, min/max/restore/close.
- [app_bar](src/features/app_bar/) — file commands, undo/redo, definition editors, analysis/result controls, camera tools (pan, orbit, zoom, reset, planes).
- [action_toolbar](src/features/action_toolbar/) — icon strip for Node, Frame, Shell, Move, Copy, and Divide.
- [tree_panel](src/features/tree_panel/) — Model Tree for geometry, definitions, assignments, loads, and opening editors.
- [notification](src/features/notification/) — displays messages and errors that expire automatically or can be dismissed.

### Modeling and viewport

- [cad_view](src/features/cad_view/) — 3D camera, pointer input, snapping, and wgpu rendering (geometry, labels, restraints, loads, selection, overlays).
- [viewport_display](src/features/viewport_display/) — visibility toggles for objects, labels, local axes, and load filters (case, type, direction).
- [selection](src/features/selection/) — tracks selected nodes, frames, and shells and supports window (left-to-right) and crossing (right-to-left) selection.
- [properties_panel](src/features/properties_panel/) — shows creation inputs, default assignments, and grouped properties for the current selection in the right sidebar.
- [transform](src/features/transform/) — previews moves and copies using two points or X/Y/Z offsets, divides frames, and handles selection deletion.

### Model definitions

- [material](src/features/material/) — edits named materials and shows the shear modulus derived from Young's modulus and Poisson's ratio.
- [frame_section](src/features/frame_section/) — rectangular and circular sections with preview, area, and moments of inertia.
- [shell_section](src/features/shell_section/) — named shell sections with validated thickness.
- [load](src/features/load/) — create, rename, delete load cases grouping nodal, frame, and shell loads.

### Project files and analysis

- [project_file](src/features/project_file/) — opens and saves projects in the background, tracks the file path, and prepares snapshots for analysis.
- [run_modal](src/features/run_modal/) — selects load cases and coordinates the solver process.
- [run_report](src/features/run_report/) — solver progress UI (stage, model stats, elapsed and remaining time).
- [model_locker](src/features/model_locker/) — locks edits while matching results are attached. Unlocking clears result views and deletes the output file.
- [output](src/features/output/) — loads a solved case and configures three viewport result views.
  - [deformed_shape](src/features/output/deformed_shape/) — scaled nodal displacements on frames and shells.
  - [frame_diagram](src/features/output/frame_diagram/) — axial, shear, torsion, and bending diagrams along frames.
  - [shell_diagram](src/features/output/shell_diagram/) — shell force/moment color contours and legend range.

## Project files and solver process

[Project files](src/features/project_file/) store engineering inputs in a JSON `ProjectSnapshot`. For example, solving `bridge.json` starts a headless worker that verifies the saved model and writes displacements, reactions and shell resultants to `bridge.h5`. The UI stays locked until results are published.

When a project reopens, the app checks the model fingerprint, load case IDs and dataset dimensions before attaching results.

## Libraries

- `iced` — desktop UI framework, SVG rendering, and `wgpu`-backed 3D CAD viewport.
- `indexmap` — ordered maps and sets.
- `faer` — sparse matrix storage and Cholesky factorization for the FEM solver.
- `spade` — constrained Delaunay triangulation for cross-section meshing.
- `hdf5-writer` / `hdf5-reader` — binary HDF5 I/O for analysis results (`.h5`).
- `serde` / `serde_json` — project model serialization (`.json`) and solver payloads.
- `rfd` — native OS Open and Save As file dialogs.
- `tempfile` — temporary files for safe solver job and output handling.
- `resvg`, `ico`, `winresource` (build) — rasterize the SVG app icon and embed it on Windows.
