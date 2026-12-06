# Changelog

All notable changes are listed here. Format: [Keep a Changelog](https://keepachangelog.com/), versions follow [SemVer](https://semver.org/).

## [Unreleased]

### Added
- egui version: the Properties panel has the same controls as the winit one (toggle, reset, slider, two draggable number fields instead of knobs), from egui's own widgets, with their values kept when the panel moves between windows.
- Winit version: the Properties panel now has real controls (toggle, reset button, slider, two knobs, number displays), in the main window and in its own window, with their values kept when it moves. Drag the strip on top of it to detach or dock it; the controls never start a drag. The main window opens taller (360 x 500 points).
- Winit version: `cargo run -p rust-dock-winit -- --controls` also opens a test window with a toggle, a button, a slider, two knobs and number displays, all drawn from shapes (hold Shift for fine changes, double-click a slider or knob to reset it).
- Winit version: the drag ghost has rounded, see-through corners on Windows. Elsewhere, or with `DOCK_OPAQUE=1`, it is a plain rectangle. `DOCK_TRACE=1` also prints each window's size.
- Winit version: moving the pointer only redraws when a button's highlight changes, and then only the buttons involved are handed to the system. `DOCK_TRACE=1` prints each frame's time.
- Winit version: while a panel is dragged outside its window, a small ghost window in the panel's colour follows the pointer (not on Wayland, where the program cannot read the window position).
- Winit version: drag a panel's block (it dims while dragged) out of the main window and let go outside it to detach it there; drag a detached panel's block over the main window and let go to dock it again. Where the platform gives no window position (Wayland) a panel dragged out opens where the system puts it, and dragging back is not available.
- Drag a detached panel's strip over the main window and let go to dock it again.
- Drag a panel's tab out of the window and let go outside it to detach the panel there.
- A message in the main window when every panel has been detached, instead of a blank window.
- A window: right-click a panel tab and choose "Detach to window" to move it into its own window. Use "Dock back" or close that window to return it.
- Panel layout rules: a panel is either docked or detached, and can move between the two.
