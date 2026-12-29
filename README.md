## Godot Cube Solver

<img width="200" alt="Screenshot_1" src="https://github.com/user-attachments/assets/23f65a47-5ef7-45f2-b63b-bd60c7d2f3b9" />
<img width="200" alt="Screenshot_2" src="https://github.com/user-attachments/assets/3316ed75-af3f-4b63-8824-784a55fd2fe4" />
<img width="200" alt="Screenshot_3" src="https://github.com/user-attachments/assets/aca1c4d3-97d2-461a-a23b-18535b5ed122" />
<img width="200" alt="Screenshot_4" src="https://github.com/user-attachments/assets/487f98bf-1fa0-444a-a544-dc9de3e48a32" />


An offline Godot 4.8 app for solving 3×3 and 4×4 cubes. A Rust GDExtension handles
both sizes. Godot draws the cube and plays the solution one move at a time.

### Using the app

Choose a size and tap the stickers to enter the colors. Use each color 9 times
on a 3×3 or 16 times on a 4×4. Press `Solve`, then use `Next` and `Prev` to step
through the moves. `Stop` cancels a pending result. The reduction search checks
for cancellation between steps. A running Min2Phase call finishes in its worker
thread and the app discards its result.

On both sizes, the solved cube has white on top, green in front and red on
the right. Yellow is opposite white, blue is opposite green and orange is
opposite red. If your cube swaps blue and yellow, enter the colors as you see
them. Both solvers recognize that arrangement too.

The rotation panel follows the MoYu booklet. Read each turn while looking
straight at the named face. A prime (`'`) reverses the turn and a trailing
`2` means 180°.

| Move | Layers turned clockwise |
| --- | --- |
| `R` | Rightmost layer |
| `r` | Both right layers together |
| `MR` | Second layer from the right only |

The same rule applies to `U R F D L B`. For example, `r U2 r'` moves centers
and `u' R U R' F R' F' R u` pairs edges.

### Scan a cube

Choose 3×3 or 4×4, tap the camera to the right of the book and allow camera
access. Hold the cube straight on in diffuse light. The 3D cube turns to the
same starting view as Reset.
Align the stickers with the camera image on the cube. The counters above
the cube show provisional color totals until all six faces are scanned.
Hold still for automatic capture or tap `Capture`. Confirm with `Next` or
tap the camera icon to retake that face.

Turn the entire puzzle without moving individual layers. Start with any face.
Bring the right face into view, then the back, then the left, keeping the same
side on top. Return to the front before tipping the top toward the camera.
Return to the front again before showing the bottom.

After the sixth capture the camera stops and the cube faces forward.
Drag to inspect it. The status shows whether the captured colors describe a
possible cube. To rescan a face, turn it toward you and tap the camera next
to the book.

Tap `Autofix` to fit the six measured colors with equal sticker counts and
check the puzzle, including possible face rotations. Green outlines show
which stickers changed. Tap `Undo` to return to the original scan. If the
app cannot find a clear correction, it keeps the original colors.

`Apply` replaces the current puzzle with the displayed colors even if the
scan needs corrections. Use the palette to fix individual stickers before
tapping `Solve`. Android Back discards the scan.

#### Optional sample collection

Tap `Samples off` on the first face to enable sample collection. The app remembers
this setting. When enabled it holds the six accepted crops in memory. Use
`Save ZIP` after the sixth capture, before applying or cancelling, to keep
a copy. You can also save a failed scan. The app does not upload images.

The archive contains six PNG crops without overlays and `scan.json`.
Each face is in camera orientation. The JSON uses URFDLB order, row by row.
`samples_srgb` contains averaged RGB hex values. `recognized` records the
initial labels and `reviewed` includes corrections. Rotate each image by
`clockwise_quarter_turns` to match the reviewed labels. `valid` means the
cube passed the puzzle checks. Verify the colors against the photos before
using them as reference labels.

### Build and run

Install Rust 1.94 or newer, Make and Godot 4.8. The extension uses the Godot 4.7
API bundled with godot-rust 0.5.6. Build it for the editor's platform before
importing the project. On Linux x86-64 run

```sh
make linux
godot --headless --editor --import
godot
```

Use `make macos` on macOS or `make windows` on Windows x86-64 with a Unix shell.
The build places the native library in `addons/solver/bin`.

For Android ARM64, install the Godot 4.8 export templates, Android SDK Platform 36,
Build Tools 36.1.0 and the NDK. Configure the Android SDK and JDK 17 paths in
Godot and set `ANDROID_NDK_HOME` to the NDK directory.
The Makefile defaults to a Linux x86-64 host. On macOS set `NDK_HOST=darwin-x86_64`.

```sh
rustup target add aarch64-linux-android
make android
godot --headless --export-debug Android solver.apk
```

For the iOS device target, install the Apple toolchain on macOS and run
`rustup target add aarch64-apple-ios` followed by `make ios`.

### Solver

Both sizes use `min2phase` 0.2.4. The 3×3 solver allows up to 22 moves,
as does the direct 3×3 finish on a 4×4 with uniform centers and paired
edges. The solver corrects orientation and permutation parity when needed.

For a mixed 4×4, the solver tries six assignments of opposite colors and
keeps twelve ways to split the edges. It searches for moves that pair the
edges and solve the centers together. If the search runs out of candidates,
it can also pair the edges and finish the centers separately.

The solver compares complete solutions, including the Min2Phase finish
with a limit of 21 moves. It combines turns about the same axis and
checks the shortest result by replaying it on the original cube.
Each displayed move counts once, including half turns and wide turns.

Cargo uses the Cube4 data in `rust/tables` to build tables for the last
four moves of the edge split, the last six moves of the joint search and
the routes that solve centers while preserving pairs. The extension embeds
these tables. Min2Phase initializes its own tables once per process.

The 4×4 reduction code and tables are adapted from
[MrDenzzz/cube-solver](https://github.com/MrDenzzz/cube-solver/tree/950fa93285640b2e64431a74186513f31d43b613)
([MIT](LICENSE), Copyright (c) 2026 Denis).

To regenerate the two base files, check out the linked commit and link
`packages/cube-core` as `node_modules/@cube/core` in that checkout.
Run the following from this project with Node.js 22.6 or newer.

```sh
node --experimental-strip-types tools/generate_cube4_tables.mjs /path/to/cube-solver
```

### Tests and timing

```sh
make test
godot --headless --script tests/solver_benchmark.gd -- 10000
```

`make test` builds the Linux library and runs the Rust and Godot tests.
Set `GODOT` to the executable path if needed. The benchmark uses seed 420444
and generates 25 turns per 3×3 and 40 per 4×4. It times each `CubeSolver.solve`
call, running the 3×3 cases first. Outside the timed interval, it replays the
answers using sticker permutations recorded from the animated Godot cube.
