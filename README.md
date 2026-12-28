# SHC Eco Simulator

SHC Eco Simulator is a Windows desktop layout planner for Stronghold Crusader economy setups. Place buildings and walls on a grid, configure resources and production, compare expected goods and gold per minute, and search for better layouts with the built-in optimizer.

The simulator currently covers weapon workshops, the wheat-to-bread chain, stockpile routing, building costs, iron and stone production, and an optional population/tax/food/inn economy calculation. The interface is available in English and Russian.

Production uses one Rust [full-cycle model](doc/full_cycle_model.md) for the existing weapon workshops, wheat farms, mills and bakeries. Calculations include worker handling, native animation clocks, actual flat-map routes and deposits. The [previous empirical values and formulas](doc/backups/empirical_cycles_before_replacement_2026-10-20.md) are archived as Markdown; the app has no legacy-model switch.

[DLL production research](doc/native_production_cycles.md) and the [historical wheat comparison](doc/wheat_cycle_comparison.md) contain the evidence and known movement assumptions.

## Download and run

The easiest way to use the app is to open the [GitHub Releases page](https://github.com/rustamNSU/shc-eco-simulator/releases/latest), download `SHCEcoSim.exe` from the latest release assets, and run it. No Rust installation is needed for the release executable.

Windows may show a SmartScreen warning for an unsigned community application. Confirm that the file came from this repository's Releases page before choosing to run it.

## Quick start

1. Select a building in the left column, then click a map cell to place it.
2. Place a Goods Yard. It creates four stockpiles; use the resource tools to mark the stockpiles used for Wood, Iron, Wheat, and Flour.
3. Add workshops and an Armoury for weapon production, or Farms, Wind Mills, Bakeries, and a Granary for bread production.
4. Add walls when you want to change a workshop or Bakery entry direction. The entry point is shown when **Show building entry points** is enabled.
5. Choose weapon types, Game Speed, Fear Factor, and which missing resources may be bought.
6. Press **Calculate Average**. After a map edit, the button becomes red and changes to **Recalculate** because route-dependent results are stale. Enable **Auto** to recalculate after every map change.
7. Hover over a building for its individual statistics. Use **Complete economy report** in the right column for totals and bottlenecks.
8. Optionally, open the **Optimization** tab and press **Optimize Layout** to search for a more profitable weapon layout.

The canvas accepts negative coordinates and expands automatically, keeping at least 50 cells between placed objects and its boundaries.

## Interface

The main window has three columns:

- **Building and resource tools:** place buildings, walls, and stockpile resource designations.
- **Map and simulation:** edit the layout, zoom, remove objects, replay the build order, and switch between the **Simulation** tab (workshop products, speed/fear factor, purchasable inputs, calculation) and the **Optimization** tab.
- **Settings & Economy:** show entry points and tooltips, enable optimized Fletcher routing, configure mines and population economy, and read/copy the complete report.

The map uses the full width of the middle column. Drag the splitter below it to change its height.

Choose **English** (default) or **Русский** in the **Language** menu. The choice is remembered.

### Quick stats

The bar above the map shows key values: total, Armoury and Granary gold, wheat, flour, bread, weapons, iron and wood use, workers, food eaten, and popularity. Press **⚙ Customize** to select up to 6 of them and change their order. Stale results are shown as dashes.

### Editing

- Hold the right mouse button and drag to move around the map. A right-click without dragging clears the selected tool.
- With no tool selected, drag a building with the left mouse button to move it. A red preview means the place is occupied. A Goods Yard moves as a whole; stockpile resources and anchors are kept.
- Select **Wall**, hold the left mouse button at the first cell, drag, and release at the endpoint. The preview snaps to the dominant horizontal or vertical direction.
- Walls may cross other walls, but they cannot pass through buildings.
- **Remove** followed by a left-click removes one wall cell or the complete building at that cell.
- Hold `Ctrl` while clicking a wall with **Remove** to delete that complete wall segment.
- **Remove All Walls** clears walls without removing buildings.
- **Remove All** clears the complete map.
- **Edit > Undo** or `Ctrl+Z` restores the previous map snapshot.
- **Edit > Redo** or `Ctrl+Y` reapplies an undone map snapshot.

Undo/redo covers building placement, movement and removal, anchors, wall changes, stockpile resource assignments, entry-point changes caused by geometry, canvas expansion, and bulk removal. For example, **Remove All** can be undone in one step. A new map edit after undo clears the redo chain, and opening a project starts a new history.

After a layout edit, entrances with a walkable local exit stay in place. Blocked or locally enclosed entrances are searched again in the usual side-cell order, followed by diagonal corners. This checks routes within six cells of each candidate instead of recalculating the complete economy. Opening a wall cell or removing a building also restores entrances that had no available candidate.

Simulation settings are lightweight and update their calculations directly; they are not part of map undo/redo history.

### Build timeline

The slider below the map replays the construction order step by step. Editing is disabled until you return to the last step. The timeline is inactive for projects without a recorded order; **Remove All** starts a new record.

### Layout optimizer

The optimizer runs a multithreaded simulated annealing search and maximizes net weapon gold per minute. It needs an Armoury, at least one workshop, and a marked stockpile for each required resource (Wood or Iron). Bread production and iron mines are not part of the score.

Stockpiles, Goods Yards, existing walls, and anchored buildings stay in place. To pin a building, select **⚓ Anchor** on the Optimization tab and click it.

| Setting | Meaning |
| --- | --- |
| Iter/thread | Search iterations per thread. More takes longer but can give better results |
| Threads | Number of parallel search threads |
| Walls | Maximum wall attempts per solution. One wall can turn the entrances of a whole workshop row; `0` disables walls |
| Stock gap | Keeps one free cell around stockpiles, including diagonals |
| Groups | Buildings that touch in the source layout move and rotate as one group |
| Cluster | With **Groups**, limits the number of buildings in merged groups; `0` means no limit |

Press **Optimize Layout** to start and **Stop** to finish early. Up to 3 best variants are shown. After the search, select a variant to preview it on the map with its build timeline, then press **Apply** or **Cancel**. Save the project before **Apply** if you want to keep the current layout. Variants are kept in memory only.

### Reports and tooltips

**Show simulation tooltips** is enabled by default. Building tooltips appear in the bottom-right corner of the map and report the relevant weapon, wheat, flour, bread, route, and gold rates.

The **Complete economy report** is a scrollable, read-only text field. Click inside it and use normal text selection or `Ctrl+A`, then `Ctrl+C`, to copy the report into a message, spreadsheet, or text file. Calculated paths and report text are regenerated rather than stored in project files.

## Save, open, and share projects

Use the **File** menu:

| Action | Shortcut | Behavior |
| --- | --- | --- |
| Open | `Ctrl+O` | Opens any compatible project JSON file |
| Open Recent | — | Opens the most recent project that still exists |
| Save | `Ctrl+S` | Saves to the current filename, or asks for one if the project is untitled |
| Save As | `Ctrl+Shift+S` | Saves a copy under another filename |

The default Windows project folder is:

```text
%LOCALAPPDATA%\SHCEcoSimulator\Projects
```

Projects are portable JSON files. They include canvas bounds, building IDs and coordinates, anchors, Goods Yard groups, stockpile resources, entry points, walls, build order, weapon/resource settings, Game Speed, Fear Factor, mine counts, population, inns, tax, and food ratio. Opening a project reconstructs the layout and recalculates its building economy.

The recent-file list, quick stats selection, and interface language are local application state in `%LOCALAPPDATA%\SHCEcoSimulator`; they are not part of a shared project.

To share an economy, send its `.json` file. The recipient can save it anywhere and open it with **File > Open**.

## Example economies

Ready-made layouts are available in [`examples/`](examples/). They include weapon-and-bread layouts, large bread economies, and smaller test layouts. The current project format is version 3; version 1 and 2 files, including the examples, still load.

To use one without cloning the repository:

1. Open the JSON file on GitHub.
2. Choose **Download raw file** and keep the `.json` extension.
3. Start SHC Eco Simulator and select **File > Open**.

You can also download the repository ZIP and open an example directly from its extracted `examples` folder.

## Build from source

Install a current stable Rust toolchain, then run from the repository root:

```powershell
cargo run -p gui
```

Build an optimized Windows executable:

```powershell
cargo build --release -p gui
```

The locally built executable is `target\release\SHCEcoSim.exe`. Windows builds use Slint's software renderer so the app does not depend on OpenGL driver compatibility or Windows compatibility mode.

Run the validation suite with:

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace
```

## Developer documentation

- [Full production-cycle model](doc/full_cycle_model.md) - active timing rules, limitations and native regression anchors.
- [Architecture](doc/architecture.md) — crate responsibilities, UI/backend data flow, history, persistence, and extension points.
- [Simulation model](doc/simulation_model.md) — placement, routing, production formulas, costs, and population economy rules.
- [Unit movement speed](doc/unit_movement_speed.md) — detailed tick and movement reference.
- [Example catalog](examples/README.md) — contents and purpose of each bundled project.
- [Rust development guidelines](skills/rust.md) — project coding and testing conventions.