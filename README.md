<h1 align="center">
  <a href="https://namsyntax.github.io/Algoobser/"><img src="docs/assets/cover.webp" width="100%" alt="Algoobser — Explore 30 algorithms, step by step. Built with Rust, WebAssembly, and Svelte."></a>
</h1>

<p align="center">
  <strong><a href="https://namsyntax.github.io/Algoobser/">Open live demo ↗</a></strong>
  &emsp; <a href="https://github.com/NamSyntax/Algoobser/releases/latest">Download</a>
  &emsp; <a href="#screenshots">Screenshots</a>
  &emsp; <a href="#getting-started">Run locally</a>
  &emsp; <a href="#architecture">Architecture</a>
</p>

**Which values move when `a.swap(i, j)` runs?** Pause on a line of Rust and step through the swap. Algoobser keeps the diagram, variables, and source code in sync as you move forward or backward.

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/assets/quick-sort.png">
  <img src="docs/assets/quick-sort.gif" width="100%" alt="Quick Sort at 2× speed. Nine bars move into ascending order as the player highlights each Rust statement and updates the pivot and indices.">
</picture>

<p align="center">
  <em>Quick Sort · 56 steps at 2× speed</em> &emsp;
  <a href="https://namsyntax.github.io/Algoobser/#/quick-sort">Replay in your browser</a> &emsp;
  <a href="docs/assets/quick-sort.png">View still frame</a>
</p>

The interface and lessons are in Vietnamese. All 30 algorithms run locally in your browser. No account or backend is required.

## Screenshots

Select an image to enlarge it. Each caption takes you to the same example in the live app.

| [Browse the algorithm library][demo] | [Debug a Quick Sort partition][fault] |
| :---: | :---: |
| [![Library with category filters, search, and a featured Quick Sort lesson](docs/assets/library.png)](docs/assets/library.png) | [![Quick Sort detects the value 3 on the wrong side of pivot 4 at step 9](docs/assets/partition.png)](docs/assets/partition.png) |
| **[Dijkstra · Step 22][dijkstra]** | **[0/1 Knapsack · Step 20][knapsack]** |
| [![Dijkstra considers a path to vertex 7 through vertex 5 with a cost of 15](docs/assets/dijkstra.png)](docs/assets/dijkstra.png) | [![The knapsack table compares values 7 and 8 at capacity 6](docs/assets/knapsack.png)](docs/assets/knapsack.png) |

[demo]: https://namsyntax.github.io/Algoobser/
[fault]: https://namsyntax.github.io/Algoobser/#/quick-sort?v=1&a=7,2,5,3,4&t=0&b=1&s=9
[dijkstra]: https://namsyntax.github.io/Algoobser/#/dijkstra?v=1&a=3,8,5,4,7,5,4,8,4,8,5&t=0&b=0&s=22
[knapsack]: https://namsyntax.github.io/Algoobser/#/knapsack?v=1&a=2,3,3,4,4,5,5,8&t=7&b=0&s=20

## Try it with Quick Sort

Why does **3** end up to the right of the pivot **4**? [Open the failing step][fault] or reproduce it from the library.

1. Open **Quick Sort**, use the sliders button to enter `7, 2, 5, 3, 4`, and apply the input.
2. Select the bug button above the visualization. The player stops when the partition check fails.
3. Jump back to the loop bound. With the pivot at index 4, the faulty loop scans `0..3`. Rust excludes the upper bound, so the loop skips index 3.
4. Apply the suggested fix, `end = p`. Compare the two runs after the first pivot placement.

| Run | Step | Array after partitioning |
| --- | ---: | --- |
| Faulty | [9][fault] | `[2, 4, 5, 3, 7]` |
| Corrected | [12](https://namsyntax.github.io/Algoobser/#/quick-sort?v=1&a=7,2,5,3,4&t=0&b=0&s=12) | `[2, 3, 4, 7, 5]` |

The corrected run takes three extra steps to finish the first partition. The right partition, `[7, 5]`, is still unsorted, but both values are now at least 4.

Try `[3, 4]` and `[4, 3]` next. Can you predict which input exposes the bug?

## Algorithm library

Choose a lesson to open it in your browser, or follow a category link to read its Rust implementation.

| Category | Interactive lessons |
| --- | --- |
| [Sorting](crates/engine/src/arrays/) · 10 | [Quick Sort](https://namsyntax.github.io/Algoobser/#/quick-sort) · [Merge Sort](https://namsyntax.github.io/Algoobser/#/merge-sort) · [Bubble Sort](https://namsyntax.github.io/Algoobser/#/bubble-sort) · [Selection Sort](https://namsyntax.github.io/Algoobser/#/selection-sort) · [Insertion Sort](https://namsyntax.github.io/Algoobser/#/insertion-sort) · [Heap Sort](https://namsyntax.github.io/Algoobser/#/heap-sort) · [Shell Sort](https://namsyntax.github.io/Algoobser/#/shell-sort) · [Counting Sort](https://namsyntax.github.io/Algoobser/#/counting-sort) · [Radix Sort](https://namsyntax.github.io/Algoobser/#/radix-sort) · [Cocktail Sort](https://namsyntax.github.io/Algoobser/#/cocktail-sort) |
| [Searching](crates/engine/src/arrays/) · 5 | [Binary Search](https://namsyntax.github.io/Algoobser/#/binary-search) · [Linear Search](https://namsyntax.github.io/Algoobser/#/linear-search) · [Jump Search](https://namsyntax.github.io/Algoobser/#/jump-search) · [Interpolation Search](https://namsyntax.github.io/Algoobser/#/interpolation-search) · [Exponential Search](https://namsyntax.github.io/Algoobser/#/exponential-search) |
| [Graphs](crates/engine/src/graphs/) · 8 | [Breadth-First Search](https://namsyntax.github.io/Algoobser/#/bfs) · [Depth-First Search](https://namsyntax.github.io/Algoobser/#/dfs) · [Dijkstra](https://namsyntax.github.io/Algoobser/#/dijkstra) · [A* Search](https://namsyntax.github.io/Algoobser/#/a-star) · [Prim](https://namsyntax.github.io/Algoobser/#/prim) · [Kruskal](https://namsyntax.github.io/Algoobser/#/kruskal) · [Bellman–Ford](https://namsyntax.github.io/Algoobser/#/bellman-ford) · [Topological Sort](https://namsyntax.github.io/Algoobser/#/topological-sort) |
| [Dynamic programming](crates/engine/src/dynamic/) · 7 | [Fibonacci](https://namsyntax.github.io/Algoobser/#/fibonacci) · [Longest Increasing Subsequence](https://namsyntax.github.io/Algoobser/#/lis) · [0/1 Knapsack](https://namsyntax.github.io/Algoobser/#/knapsack) · [Coin Change](https://namsyntax.github.io/Algoobser/#/coin-change) · [Longest Common Subsequence](https://namsyntax.github.io/Algoobser/#/lcs) · [Edit Distance](https://namsyntax.github.io/Algoobser/#/edit-distance) · [Kadane’s Algorithm](https://namsyntax.github.io/Algoobser/#/kadane) |

Sorting and searching lessons accept 2–32 integers. The input editor sorts values for searches that require ordered data. Graph lessons use eight fixed vertices and eleven configurable edges. For sequence comparisons, enter both sequences as a single list and specify where the first one ends.

Quick Sort and Binary Search include deliberately faulty implementations. The source pane displays excerpts from the compiled lessons. Algoobser does not compile or execute arbitrary user code.

### Playback and sharing

| Key | Action |
| --- | --- |
| `/` | Focus the library search field |
| `Space` | Play or pause |
| `←` / `→` | Step backward or forward |
| `Home` / `End` | Jump to the first or last step |
| `↑` / `↓`, then `Enter` | With the source pane focused, select a marked line and jump to its next execution |
| `?` | Show keyboard shortcuts |

Playback speed ranges from 0.25× to 16×. Pause to predict the next operation, then step forward to check your answer.

A share link includes the lesson, input, target, variant, and step in the URL. Anyone with the link can read those values. Use a deployed site address when sharing outside your machine. Bookmarks, recent lessons, and theme preferences stay in your browser.

## Getting started

### Run a prebuilt release

Download the web ZIP from [GitHub Releases](https://github.com/NamSyntax/Algoobser/releases/latest), extract it, and serve the directory containing `index.html` over HTTP. If you have Python 3, run this command in that directory.

```sh
python3 -m http.server 8080 --bind 127.0.0.1
```

Open [localhost:8080](http://127.0.0.1:8080/). Opening `index.html` directly from the file system can prevent the browser from loading the worker and WebAssembly module.

### Build from source

You need Node.js 24 or later, pnpm 11, and [rustup](https://rustup.rs/). Run these commands from the repository root to install the [pinned Rust toolchain](rust-toolchain.toml) and start the development server.

```sh
rustup toolchain install --no-self-update
cargo install wasm-bindgen-cli --locked --version 0.2.131 --bin wasm-bindgen
pnpm install --frozen-lockfile
pnpm dev
```

Open the local URL printed by Vite. The first run compiles the Rust engine and generates the lesson catalog. After changing Rust code, run `pnpm wasm` to refresh both. For UI changes alone, `pnpm dev:ui` reuses the existing build.

If your shell cannot find Cargo after installing rustup on Linux or macOS, run `source "$HOME/.cargo/env"`.

## Architecture

The [build script](scripts/wasm.mjs) generates a static catalog from the compiled module. The browser can display the library before downloading WebAssembly. Opening a lesson starts a [Web Worker](apps/web/src/runner.worker.ts) that loads the module.

![Lesson controls send input to the Svelte player. A Web Worker runs the Rust engine and returns a recording. The player selects a frame for the visualization, source code, and variables.](docs/assets/architecture.png)

[Editable Excalidraw diagram](docs/assets/architecture.excalidraw) · [Open Excalidraw](https://excalidraw.com/)

The [Rust engine](crates/engine/src/lib.rs) validates the input and records each operation. The [Wasm interface](crates/web/src/lib.rs) returns the source excerpt and an ordered list of frames in one batch. The [player](apps/web/src/player.svelte.ts) can then jump to any step without rerunning the algorithm.

Each frame stores a snapshot, so memory use grows with the number and size of the frames. Lesson-specific input limits and a cap of 5,000 frames keep recordings bounded.

### Record a run from the command line

Reproduce the faulty Quick Sort run with the [native Rust example](crates/engine/examples/trace.rs). It reads one JSON request per line and writes one recording per line.

```sh
echo '{"id":"quick-sort","input":[7,2,5,3,4],"target":0,"bug":true}' \
  | cargo run --quiet --locked -p algo-engine --example trace > quick.json
```

Set `bug` to `false` to record the corrected run. Each frame includes a stable source marker (`site`) and a one-based line number (`line`) in the displayed excerpt.

## Testing

Install Chromium for Playwright, then run the full local checks.

```sh
pnpm exec playwright install --only-shell chromium
pnpm verify
```

`pnpm verify` checks formatting, runs Clippy, builds the app, checks Svelte components, and runs the test suites. The integration tests compare native Rust and WebAssembly recordings byte for byte. After building, run `pnpm test` for the engine and Wasm tests or `pnpm e2e` for browser tests.

[GitHub Actions](.github/workflows/ci.yml) also tests Firefox and WebKit. To match CI on a supported Linux system, install all three browsers and run the suite with `ALL_BROWSERS` enabled.

```sh
pnpm exec playwright install --with-deps --only-shell chromium firefox webkit
ALL_BROWSERS=1 pnpm e2e
```

## Deployment

```sh
pnpm build
pnpm preview
```

Publish the contents of `apps/web/dist/` to a static host over HTTP or HTTPS. Serve `.wasm` files with the `application/wasm` MIME type. Relative asset paths and hash routing support deployment under a subdirectory.

GitHub Actions saves the static build as `algoobser-web` and retains Playwright traces on browser test failures. On `master`, the workflow publishes the tested build to [GitHub Pages][demo] after the Rust and web jobs pass. Pull requests and forks run checks without deploying.

## Project notes

The [architecture guide](docs/architecture.md), [implementation plan](docs/plan.md), and [original research](docs/huong-di-algoobser.md) are in Vietnamese. The [original Python and PyQt5 prototype](legacy/pyqt/) remains available for comparison.

## Author

**NamSyntax** · [namsyntax@gmail.com](mailto:namsyntax@gmail.com)

## License

Licensed under the [Apache License 2.0](LICENSE).
