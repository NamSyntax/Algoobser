<h1 align="center">
  <a href="https://namsyntax.github.io/Algoobser/"><img src="docs/assets/cover.webp" width="100%" alt="Algoobser — Explore 30 algorithms, step by step. Built with Rust, WebAssembly, and Svelte."></a>
</h1>

<p align="center">
  <strong><a href="https://namsyntax.github.io/Algoobser/">Open live demo ↗</a></strong>
  &emsp; <a href="https://github.com/NamSyntax/Algoobser/releases/latest">Download</a>
  &emsp; <a href="#debug-quick-sort">Debug Quick Sort</a>
  &emsp; <a href="#screenshots">Screenshots</a>
  &emsp; <a href="#getting-started">Run locally</a>
  &emsp; <a href="#architecture">Architecture</a>
</p>

**Why does 3 end up to the right of 4 after the first partition?** [Open Quick Sort at step 9][fault] and trace the loop on `[7, 2, 5, 3, 4]`. Watch what happens when the loop skips the last value before the pivot.

I built Algoobser after graduation to revisit **Algorithm Analysis and Design** on my own. It started as a [Python and PyQt5 prototype](legacy/pyqt/) for Bubble Sort and Quick Sort. The browser version now has 30 lessons in Vietnamese. You can pause at a line of Rust, inspect the variables, and step back to see how the data changed.

All lessons run in your browser. You can [open the library][demo] without an account.

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/assets/quick-sort.png">
  <img src="docs/assets/quick-sort.gif" width="100%" alt="Quick Sort at 2× speed. Nine bars move into ascending order as the player highlights each Rust statement and updates the pivot and indices.">
</picture>

<p align="center">
  <em>Quick Sort · Default nine-element example · 56 steps at 2× speed</em> &emsp;
  <a href="https://namsyntax.github.io/Algoobser/#/quick-sort">Replay in your browser</a> &emsp;
  <a href="docs/assets/quick-sort.png">View still frame</a>
</p>

## Debug Quick Sort

1. [Open the failed partition][fault]. At **Bước 9** (step 9), the pivot is 4. Every value to its right should be at least 4. Look at index 3.
2. Select **Tới dòng gây lỗi** (jump to the cause). In the [Rust loop](crates/engine/src/arrays/quick.rs), the pivot index is `p = 4`. The faulty version sets `end = p - 1`. Rust excludes the upper bound of `0..3`, so the loop visits indices 0, 1 and 2.
3. Choose **Sửa thành end = p** (use the corrected bound). The player reruns the same input and shows both arrays at the first partition check.

| Run | Indices compared with the pivot | Array at the check |
| --- | --- | --- |
| [Faulty · step 9][fault] | 0, 1, 2 | `[2, 4, 5, 3, 7]` |
| [Corrected · step 12][corrected] | 0, 1, 2, 3 | `[2, 3, 4, 7, 5]` |

The extra comparison finds `3 < 4`. Quick Sort swaps 3 into the left partition and advances its boundary. Those three operations explain the jump from step 9 to step 12. The right partition `[7, 5]` can stay unsorted for now because both values are greater than the pivot.

**Try a smaller case.** Which of `[3, 4]` and `[4, 3]` exposes the same bug? In [Quick Sort](https://namsyntax.github.io/Algoobser/#/quick-sort), choose **Chỉnh dữ liệu** (edit input), enter a pair, then select **Áp dụng** (apply) and **Thử bản lỗi** (try the faulty version).

<details>
<summary>Check your prediction</summary>

With `[3, 4]`, the loop skips 3 and puts 4 first. With `[4, 3]`, the loop skips 4, but placing 3 first happens to give the right result. Both runs miss a comparison. Only the first breaks the partition rule.

</details>

## Screenshots

Select an image to enlarge it or use the link above it to open the same view in the demo.

| [Browse the algorithm library][demo] | [Debug a Quick Sort partition][fault] |
| :---: | :---: |
| [![Library with category filters, search, and a featured Quick Sort lesson](docs/assets/library.png)](docs/assets/library.png) | [![Quick Sort detects the value 3 on the wrong side of pivot 4 at step 9](docs/assets/partition.png)](docs/assets/partition.png) |
| **[Dijkstra · Step 22][dijkstra]** | **[0/1 Knapsack · Step 20][knapsack]** |
| [![Dijkstra considers a path to vertex 7 through vertex 5 with a cost of 15](docs/assets/dijkstra.png)](docs/assets/dijkstra.png) | [![The knapsack table compares values 7 and 8 at capacity 6](docs/assets/knapsack.png)](docs/assets/knapsack.png) |

[demo]: https://namsyntax.github.io/Algoobser/
[fault]: https://namsyntax.github.io/Algoobser/#/quick-sort?v=1&a=7,2,5,3,4&t=0&b=1&s=9
[dijkstra]: https://namsyntax.github.io/Algoobser/#/dijkstra?v=1&a=3,8,5,4,7,5,4,8,4,8,5&t=0&b=0&s=22
[knapsack]: https://namsyntax.github.io/Algoobser/#/knapsack?v=1&a=2,3,3,4,4,5,5,8&t=7&b=0&s=20
[corrected]: https://namsyntax.github.io/Algoobser/#/quick-sort?v=1&a=7,2,5,3,4&t=0&b=0&s=12

## Algorithm library

Choose a lesson to open it in your browser, or follow a category link to read its Rust implementation.

| Category | Interactive lessons |
| --- | --- |
| [Sorting](crates/engine/src/arrays/) · 10 | [Quick Sort](https://namsyntax.github.io/Algoobser/#/quick-sort) · [Merge Sort](https://namsyntax.github.io/Algoobser/#/merge-sort) · [Bubble Sort](https://namsyntax.github.io/Algoobser/#/bubble-sort) · [Selection Sort](https://namsyntax.github.io/Algoobser/#/selection-sort) · [Insertion Sort](https://namsyntax.github.io/Algoobser/#/insertion-sort) · [Heap Sort](https://namsyntax.github.io/Algoobser/#/heap-sort) · [Shell Sort](https://namsyntax.github.io/Algoobser/#/shell-sort) · [Counting Sort](https://namsyntax.github.io/Algoobser/#/counting-sort) · [Radix Sort](https://namsyntax.github.io/Algoobser/#/radix-sort) · [Cocktail Sort](https://namsyntax.github.io/Algoobser/#/cocktail-sort) |
| [Searching](crates/engine/src/arrays/) · 5 | [Binary Search](https://namsyntax.github.io/Algoobser/#/binary-search) · [Linear Search](https://namsyntax.github.io/Algoobser/#/linear-search) · [Jump Search](https://namsyntax.github.io/Algoobser/#/jump-search) · [Interpolation Search](https://namsyntax.github.io/Algoobser/#/interpolation-search) · [Exponential Search](https://namsyntax.github.io/Algoobser/#/exponential-search) |
| [Graphs](crates/engine/src/graphs/) · 8 | [Breadth-First Search](https://namsyntax.github.io/Algoobser/#/bfs) · [Depth-First Search](https://namsyntax.github.io/Algoobser/#/dfs) · [Dijkstra](https://namsyntax.github.io/Algoobser/#/dijkstra) · [A* Search](https://namsyntax.github.io/Algoobser/#/a-star) · [Prim](https://namsyntax.github.io/Algoobser/#/prim) · [Kruskal](https://namsyntax.github.io/Algoobser/#/kruskal) · [Bellman–Ford](https://namsyntax.github.io/Algoobser/#/bellman-ford) · [Topological Sort](https://namsyntax.github.io/Algoobser/#/topological-sort) |
| [Dynamic programming](crates/engine/src/dynamic/) · 7 | [Fibonacci](https://namsyntax.github.io/Algoobser/#/fibonacci) · [Longest Increasing Subsequence](https://namsyntax.github.io/Algoobser/#/lis) · [0/1 Knapsack](https://namsyntax.github.io/Algoobser/#/knapsack) · [Coin Change](https://namsyntax.github.io/Algoobser/#/coin-change) · [Longest Common Subsequence](https://namsyntax.github.io/Algoobser/#/lcs) · [Edit Distance](https://namsyntax.github.io/Algoobser/#/edit-distance) · [Kadane’s Algorithm](https://namsyntax.github.io/Algoobser/#/kadane) |

Sorting and searching lessons accept 2–32 integers. The input editor sorts values for searches that require ordered data. Graph lessons use eight fixed vertices and eleven configurable edges. For sequence comparisons, enter both sequences as a single list and specify where the first one ends.

The two debugging lessons ask different questions. Quick Sort checks whether each value landed on the correct side of the pivot. [Binary Search](https://namsyntax.github.io/Algoobser/#/binary-search?v=1&a=1,2&t=3&b=1&s=0) checks whether the search interval shrinks. For the latter, press **End** to see why looking for 3 in `[1, 2]` can stall.

The source pane shows excerpts from the compiled Rust lessons. You can change the input and select a built-in variant. The app does not run user-supplied code.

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

Open [the library](http://127.0.0.1:8080/), then try the [local Quick Sort example](http://127.0.0.1:8080/#/quick-sort?v=1&a=7,2,5,3,4&t=0&b=1&s=9). Look for **Bước 9** and the highlighted 3. Press **Ctrl+C** in the terminal to stop the server.

If the library opens but a lesson fails to load, check the address bar. A `file://` URL can prevent the browser from loading the worker and WebAssembly module.

### Build from source

Install Node.js 24 or later, [pnpm 11.25.0](package.json) and [rustup](https://rustup.rs/). From the repository root, install the [pinned Rust toolchain](rust-toolchain.toml) and start the development server.

```sh
rustup toolchain install --no-self-update
cargo install wasm-bindgen-cli --locked --version 0.2.131 --bin wasm-bindgen
pnpm install --frozen-lockfile
pnpm dev
```

Look for `Built 30 lessons`, then open the local URL printed by Vite. Press **Ctrl+C** to stop the server. After changing Rust code, run `pnpm wasm` to rebuild the engine and catalog. For UI changes alone, `pnpm dev:ui` reuses the existing build.

If your shell cannot find Cargo after installing rustup on Linux or macOS, run `source "$HOME/.cargo/env"`.

## Architecture

How can the player jump from the failing check back to the line that caused it? The browser records a run once, then reads the selected step from that recording.

![Lesson controls send input to the Svelte player. A Web Worker runs the Rust engine and returns a recording. The player selects a frame for the visualization, source code, and variables.](docs/assets/architecture.png)

[Editable Excalidraw diagram](docs/assets/architecture.excalidraw) · [Open Excalidraw](https://excalidraw.com/)

**At build time**, the [build script](scripts/wasm.mjs) compiles Rust to WebAssembly and calls `lessons()` on that module to generate `catalog.json`. The library can show all 30 lessons before the browser downloads the Wasm binary.

**When you open a lesson**, the [Svelte player](apps/web/src/player.svelte.ts) sends the lesson ID, input, target and variant to a [Web Worker](apps/web/src/runner.worker.ts). The worker calls [`run()`](crates/web/src/lib.rs). The [Rust engine](crates/engine/src/lib.rs) validates the request and records the steps. The worker returns the source excerpt and all frames in one message.

**During playback**, the player reads a snapshot by index. Each frame has a [source marker](crates/engine/src/source.rs) and a line number. In the faulty Quick Sort run, [the jump button](apps/web/src/Exercise.svelte) takes you from the failed `check` to the last `bound` marker. Applying the fix creates a new recording and pairs the two runs at the same partition check, even though their step numbers differ.

Snapshots make seeking fast, but memory use grows with the number and size of the frames. Each lesson limits the input size, and the recorder rejects runs longer than 5,000 frames.

### Record a run from the command line

From the repository root, use the [native Rust example](crates/engine/examples/trace.rs) to capture the faulty Quick Sort run without a browser. It reads one JSON request per line and writes one recording per line.

```sh
echo '{"id":"quick-sort","input":[7,2,5,3,4],"target":0,"bug":true}' \
  | cargo run --quiet --locked -p algo-engine --example trace > quick.json
```

In `quick.json`, look for `frames[9]` with `kind` set to `error` and `site` set to `check`. Its `line` is the one-based line number in the displayed excerpt. Set `bug` to `false` and save to a different file to inspect the successful check at `frames[12]`.

## Testing

Install Chromium for Playwright, then run the full local checks.

```sh
pnpm exec playwright install --only-shell chromium
pnpm verify
```

`pnpm verify` checks formatting, runs Clippy, builds the app, checks Svelte components, and runs the test suites. The [integration tests](tests/engine.test.mjs) compare native Rust and WebAssembly recordings byte for byte. The [browser tests](tests/studio.spec.ts) repeat the Quick Sort exercise and check both arrays. After building, run `pnpm test` for the engine and Wasm tests or `pnpm e2e` for browser tests.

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

Open the URL printed by Vite to preview the build. Press **Ctrl+C** to stop the preview server.

Publish the contents of `apps/web/dist/` to a static host over HTTP or HTTPS. Serve `.wasm` files with the `application/wasm` MIME type. Relative asset paths and hash routing support deployment under a subdirectory.

GitHub Actions saves the static build as `algoobser-web` and retains Playwright traces on browser test failures. On `master`, the workflow publishes the tested build to [GitHub Pages][demo] after the Rust and web jobs pass. Pull requests and forks run checks without deploying.

## Project notes

The [architecture guide](docs/architecture.md), [implementation plan](docs/plan.md) and [original research](docs/huong-di-algoobser.md) are in Vietnamese.

## License

Licensed under the [Apache License 2.0](LICENSE).

**Author** [NamSyntax](https://github.com/NamSyntax) · [namsyntax@gmail.com](mailto:namsyntax@gmail.com)
