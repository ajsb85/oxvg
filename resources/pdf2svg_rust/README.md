# pdf2svg-rs

`pdf2svg-rs` is a high-performance, command-line utility written in Rust for converting PDF documents into Scalable Vector Graphics (SVG). It leverages the robust `poppler` library for PDF rendering and `cairo` for SVG surface generation, ensuring accurate representation of the original document.

Additionally, this tool includes a post-processing step that parses and re-serializes the generated SVG to simplify the structure, making it potentially more suitable for specific downstream applications or clean-up tasks.

## Features

-   **High Fidelity Conversion:** Uses `poppler-rs` to render PDF pages exactly as they appear.
-   **Batch Processing:** Supports converting single pages or all pages of a document at once.
-   **SVG Optimization/Simplification:** Includes a custom post-processing pipeline using `usvg` to parse and re-serialize the SVG data, potentially normalizing path data and transforms.
-   **Rust-Powered:** Benefits from Rust's safety and performance.

## Installation

### Prerequisites

You need to have the system development libraries for `poppler` and `cairo` installed (via `pkg-config`).

**On Ubuntu/Debian:**
```bash
sudo apt-get install libpoppler-glib-dev libcairo2-dev libpango1.0-dev
```

**On Fedora:**
```bash
sudo dnf install poppler-glib-devel cairo-devel pango-devel
```

**On macOS (Homebrew):**
```bash
brew install poppler cairo pango
```

### Building from Source

```bash
git clone https://github.com/ajsb85/pdf2svg_rust.git
cd pdf2svg_rust
cargo build --release
```

The binary will be located at `target/release/pdf2svg_rust`.

## Usage

```bash
pdf2svg_rust [OPTIONS] <INPUT> <OUTPUT> [PAGE]
```

### Arguments

-   `<INPUT>`: Path to the input PDF file.
-   `<OUTPUT>`: Path to the output SVG file. If converting multiple pages, use `%d` in the filename to represent the page number (e.g., `page_%d.svg`).
-   `[PAGE]`: Page number to convert (1-based index). Defaults to `1`. Use `all` to convert the entire document.

### Examples

**Convert the first page:**
```bash
pdf2svg_rust input.pdf output.svg
```

**Convert the 5th page:**
```bash
pdf2svg_rust input.pdf output.svg 5
```

**Convert all pages:**
```bash
pdf2svg_rust input.pdf page_%d.svg all
```

## Technical Details

### Architecture

The application operates in two main stages:

1.  **Rendering (PDF → Raw SVG):**
    -   The PDF is loaded using `poppler-rs`, which provides a high-level wrapper around the glib-based Poppler API.
    -   A Cairo `SvgSurface` is created with the dimensions of the target page.
    -   The page is rendered onto this surface. Cairo handles the vector drawing commands, converting PDF primitives into SVG paths, text, and images.
    -   This results in a technically correct but potentially complex SVG file directly from Cairo.

2.  **Simplification (Raw SVG → Clean SVG):**
    -   The tool reads the raw SVG bytes back from the disk.
    -   It uses `usvg` (a strictly spec-compliant SVG parser used by `resvg`) to parse the SVG into a DOM-like tree structure (`usvg::Tree`).
    -   A custom serializer traverses this tree.
    -   **Node Traversal:** It iterates through `Group` and `Path` nodes.
    -   **Transform Normalization:** It explicitly writes out transform matrices if they are not identity.
    -   **Path Data:** It iterates through path segments (`MoveTo`, `LineTo`, `CubicTo`, etc.) and writes them as standard SVG `d` attribute strings. This ensures a consistent format for path data.
    -   **Attribute Handling:** It selectively handles fill and stroke attributes (colors, opacity, width), effectively stripping out unsupported or complex attributes (like masks, filters, or clip paths) that are not explicitly handled in the `match` arms of the `write_node` function. *Note: This acts as a filter, potentially simplifying the SVG for plotters or specific renderers, but may result in visual loss for complex PDFs.*

### Dependencies

-   **`poppler-rs` / `cairo-rs` / `glib`**: The core rendering stack. Bridges Rust to the C/C++ GNOME ecosystem libraries.
-   **`usvg`**: Used for the robust parsing of the intermediate SVG to allow for structural introspection and re-serialization.
-   **`clap`**: Handles command-line argument parsing.
-   **`anyhow`**: Provides ergonomic error handling.

## License

[License Name] - See the LICENSE file for details.
