# FEA Tec

FEA Tec is a Rust desktop application for structural finite element analysis. You can build a 3D model from nodes, frames, and shells, assign properties and loads, solve selected load cases, and inspect the results in the same viewport.

[src/main.rs](src/main.rs) starts the application in one of two modes. A normal launch restores the window layout and starts the Iced interface. During analysis, the app launches a second copy of the executable with `--solve` to run the solver without opening another window.

## Source modules

| Folder                          | What it does                                                                                                                                                                                                                                                                                                     |
| ------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [app](src/app/)                 | Coordinates the model, feature state, shortcuts, dialogs, and project lifecycle. [model_ops](src/app/model_ops/) applies edits and keeps related assignments consistent. [history](src/app/history/) records committed changes for undo and redo.                                                                |
| [composition](src/composition/) | Connects the application to its dependencies and UI. [dependencies.rs](src/composition/dependencies.rs) supplies project storage at startup. [ui](src/composition/ui/) passes state and callbacks to the header, tree, viewport, properties panel, and dialogs.                                                  |
| [core](src/core/)               | Provides reusable controls, theme settings, notifications, and shared result-view state. [data](src/core/data/) reads and writes project JSON, validates saved models, and checks that HDF5 results belong to the current model.                                                                                 |
| [eng](src/eng/)                 | Performs engineering calculations. [section](src/eng/section.rs) computes cross-section properties. [fem_solver](src/eng/fem_solver/) assembles and solves the frame and shell equations. [post_processor](src/eng/post_processor/) converts solved values into deformed geometry, force diagrams, and contours. |
| [features](src/features/)       | Implements the tools, panels, dialogs, and workflows described below. Each feature receives its inputs and reports actions through the application shell.                                                                                                                                                        |
| [main_window](src/main_window/) | Lays out the header, side panels, viewport, and overlays. Handles window actions, panel resizing, and saving and restoring the layout.                                                                                                                                                                           |
| [models](src/models/)           | Defines geometry, materials, sections, restraints, loads, and assignments. `ProjectSnapshot` groups the engineering data saved with a project. The module also defines selection, visibility, viewport, and result types shared across the app.                                                                  |

## Features

Most features separate calculation and validation rules (`domain`), file or process access (`data`), and interactive state and controls (`view`). Within `view`, components display the current state and call ViewModel methods when the user acts. Features communicate through callbacks wired in [composition/ui](src/composition/ui/).

### Window and navigation

| Feature                                        | What it does                                                                                                                                                  |
| ---------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [top_system_bar](src/features/top_system_bar/) | Provides the custom title bar with the window menu, drag area, and minimize, maximize, restore, and close controls.                                           |
| [app_bar](src/features/app_bar/)               | Groups file commands, undo and redo, definition editors, analysis, and result controls. It also offers pan, orbit, zoom, reset, and standard plane views.     |
| [action_toolbar](src/features/action_toolbar/) | Selects the active modeling tool from an icon strip. Node, Frame, and Shell create geometry. Move and Copy act on the selection.                              |
| [tree_panel](src/features/tree_panel/)         | Organizes geometry and reusable definitions in the Model Tree. Select an object to inspect it, review its assignments and loads, or open a definition editor. |

### Modeling and the viewport

| Feature                                            | What it does                                                                                                                                                                                                           |
| -------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [cad_view](src/features/cad_view/)                 | Handles camera movement, pointer input, and snapping in the 3D viewport. Its wgpu renderer draws geometry, labels, restraints, loads, selections, and analysis overlays.                                               |
| [viewport_display](src/features/viewport_display/) | Controls which objects, labels, and local axes appear. The load controls select a case and filter displayed loads by type and direction.                                                                               |
| [selection](src/features/selection/)               | Tracks selected nodes, frames, and shells. Drag left to right for a window selection or right to left to include objects that cross the box boundary.                                                                  |
| [properties_panel](src/features/properties_panel/) | Shows creation inputs and default assignments for the active tool. For selected objects, it groups geometry, local axes, assignments, restraints, and loads. Save submits the changes together as one `PropertyPatch`. |
| [transform](src/features/transform/)               | Plans a move or repeated copies of the selection. It derives the translation from two points or typed X, Y, and Z offsets and checks the proposed geometry before committing.                                          |

### Reusable model definitions

The editors below manage definitions shared by the project. The properties panel applies those definitions to individual objects or a selection.

| Feature                                      | What it does                                                                                                                                              |
| -------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [material](src/features/material/)           | Edits named materials, validates unit weight, Young’s modulus, and Poisson’s ratio, and calculates the corresponding shear modulus.                       |
| [frame_section](src/features/frame_section/) | Defines rectangular and circular frame cross-sections. It previews the shape and displays calculated properties such as area and moments of inertia.      |
| [shell_section](src/features/shell_section/) | Maintains named shell sections and validates their thickness. Multiple shells can reference the same section.                                             |
| [load](src/features/load/)                   | Creates, renames, and deletes load cases. A case groups the nodal, frame, and shell loads entered in the properties panel so they can be solved together. |

### Project files and analysis

| Feature                                    | What it does                                                                                                                                                                       |
| ------------------------------------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [project_file](src/features/project_file/) | Handles Open, Save, and Save As in the background. Tracks the project path and prepares a saved snapshot for analysis.                                                             |
| [run_modal](src/features/run_modal/)       | Lets the user choose load cases and starts the solver process. The worker verifies the saved model, runs the calculations, reports progress, and writes the HDF5 results.          |
| [run_report](src/features/run_report/)     | Turns solver updates into a progress display with the current stage, model statistics, elapsed time, and estimated time remaining.                                                 |
| [model_locker](src/features/model_locker/) | Prevents edits while matching results are attached and checks for existing results when a project opens. Unlocking clears the result views and removes the associated output file. |
| [output](src/features/output/)             | Lets the user choose a solved load case and configure how its results appear in the viewport. Its three views are listed below.                                                    |

### Result views inside `output`

- [deformed_shape](src/features/output/deformed_shape/) uses nodal displacements to show how frames and shells deform. The display scale makes small movements easier to see.
- [frame_diagram](src/features/output/frame_diagram/) plots a selected internal force or moment along each frame, including axial force, shear, torsion, and bending.
- [shell_diagram](src/features/output/shell_diagram/) maps a selected shell force or moment component to a color contour and calculates the range for the legend.

## How the modules work together

**Editing a frame.** Select a frame in the tree or viewport. The properties panel reads the selection and offers sections from the project library. When you save a new assignment, the app applies the patch through `model_ops` and records the edit in `history`. Undo restores the previous assignment.

**Running an analysis.** For a project saved as `bridge.json`, the solver checks that the file matches the model submitted by the app. It solves the selected cases and writes displacements, reactions, and any shell resultants to `bridge.h5`. The project JSON stays separate from the results. When you reopen the project, the app checks the model fingerprint, load cases, and result dimensions before making those results available.
