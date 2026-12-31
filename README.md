# FEA Tec

> Early development: code will change often and large refactors are expected at this stage.

FEA Tec is a Rust desktop app for 3D structural finite element analysis. Build models from nodes, frames, and shells, assign properties and loads, solve load cases, and inspect results in the same viewport.

![FEA Tec screenshot](screenshots/image.png)

## Run

```bash
cargo run
```

[src/main.rs](src/main.rs) launches the Iced UI with saved window layout. During analysis, the app spawns itself with `--solve` to run headless.

## Source modules

| Module | Responsibility |
| --- | --- |
| [composition](src/composition/) | [Startup](src/composition/dependencies.rs) restores the window layout and injects services. [UI composition](src/composition/ui/) connects the header, tree, viewport, properties panel, and dialogs to the app. |
| [app](src/app/) | [App](src/app/shell.rs) owns the live model, feature ViewModels, and history. [Signals](src/app/signals/) route input, shortcuts, and background task results. |
| [main_window](src/main_window/) | Arranges panels and overlays, handles resizing, and persists the window layout. |
| [features](src/features/) | Implements the independent UI features [listed below](#features). |
| [models](src/models/) | Defines engineering data, IDs, stores, [UI state](src/models/state/), and [result types](src/models/output/). `ProjectSnapshot` groups only the engineering inputs. |
| [core](src/core/) | Houses [business rules and validation](src/core/domain/), [project and result I/O](src/core/data/), shared [components](src/core/components/), [theme](src/core/theme/), and utilities. |
| [edit](src/edit/) | Applies model changes through [model_ops](src/edit/model_ops/) and records undo and redo in [history.rs](src/edit/history.rs). |
| [eng](src/eng/) | Computes [section properties](src/eng/section.rs), [solves](src/eng/fem_solver/) Timoshenko beams and MITC3+/MITC4+ shells using sparse Cholesky factorization, and [post-processes results](src/eng/post_processor/). |

## Features

Features follow Model–View–Intent and coordinate through the app shell. Within a feature, `data` handles external access, `domain` defines feature-specific types, and `view` handles interaction. Components in `view/components/` render current values and emit messages. The ViewModel in `view/view_model.rs` manages local state and drafts. Business rules live in [core/domain](src/core/domain/).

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
- [run_modal](src/features/run_modal/) — selects load cases, spawns solver process, verifies model, reports progress, writes HDF5.
- [run_report](src/features/run_report/) — solver progress UI (stage, model stats, elapsed and remaining time).
- [model_locker](src/features/model_locker/) — locks edits while matching results are attached. Unlocking clears result views and deletes the output file.
- [output](src/features/output/) — loads a solved case and configures three viewport result views.
  - [deformed_shape](src/features/output/deformed_shape/) — scaled nodal displacements on frames and shells.
  - [frame_diagram](src/features/output/frame_diagram/) — axial, shear, torsion, and bending diagrams along frames.
  - [shell_diagram](src/features/output/shell_diagram/) — shell force/moment color contours and legend range.

## Data flow

**UI events.** [Composition](src/composition/ui/) maps feature messages to [Signal](src/app/signals/signal.rs). [App::update](src/app/signals/dispatch/update.rs) routes each signal to its handler and returns any follow-up Iced task. The next view reads the updated state.

**Model edits.** Saving selection properties submits one `PropertyPatch`. [App::edit](src/app/edits.rs) gives the operation access to geometry, definitions, assignments, and shared history. Each committed change creates one undo step. Previews, failed edits, and unchanged values leave history untouched.

**Analysis.** The worker verifies the saved model (`bridge.json`) and writes displacements, reactions, and shell resultants to a separate HDF5 file (`bridge.h5`). When a project reopens, the app checks the model fingerprint, load case IDs, and dataset dimensions before attaching results.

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
