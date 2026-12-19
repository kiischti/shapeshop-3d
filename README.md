# ShapeShop 3D

A simple, fully offline 3D design app for the classroom. Students build models from basic shapes on a millimetre grid and export them for 3D printing. No account, no internet, no browser.

## Features

- 16 shapes: box, cylinder, sphere, cone, pyramid, roof, wedge, half sphere, torus, tube, polygon, star, heart, 3D text, plus box and cylinder **holes**
- Drag shapes onto the workplane; move, lift, resize, rotate (15° steps, Shift for 1°)
- Group shapes: holes are cut out of solids (built-in CSG)
- Colours, solid/hole switch, lock, hide, align, mirror, duplicate, copy/paste, undo/redo
- Snap grid (0.1–10 mm) and adjustable workplane size
- Save/open designs (`.s3d`), import STL, export STL
- **Send to PrusaSlicer** button (right-click it to choose where PrusaSlicer is installed)
- Interface in English, French and German

## Controls

| Action | Mouse / key |
| --- | --- |
| Turn the view | right-drag |
| Slide the view | Shift + right-drag or middle-drag |
| Zoom | scroll wheel / pinch |
| Select several | drag on empty space, or Shift-click |
| Copy while moving | Alt-drag |
| Group / ungroup | Ctrl/Cmd+G, Ctrl/Cmd+Shift+G |
| Make hole / solid | H / S |
| Drop to workplane | D |
| Fit selection in view | F |
| Nudge | arrow keys (Shift = 10 mm, Ctrl/Cmd+↑↓ = lift) |

## Build

Needs [Rust](https://rustup.rs).

```sh
cargo build --release
./target/release/shapeshop3d
```

Tested on macOS. The code is meant to run on Windows and Linux too, but they haven't been tested yet.

## License

ShapeShop 3D is free software under the [GNU General Public License v3.0 or later](LICENSE).
