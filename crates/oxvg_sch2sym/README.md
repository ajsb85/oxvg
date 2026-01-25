# OXVG Schematic to Symbol Converter (`oxvg_sch2sym`)

This tool converts schematic-like SVGs (e.g. converted from PDFs) into clean, optimized symbols suitable for CAD or further processing.

## Features

*   **Flattening:** Removes all groups and `transform` attributes by baking transformations into path data.
*   **Structure Preservation:** Keeps paths separate (does not merge them) and avoids `ReusePaths` (no `<use>` elements), ensuring a flat list of simple paths.
*   **Auto-Cropping:** Calculates the exact bounding box of all paths and updates the SVG `viewBox`, `width`, and `height` to tightly fit the content.

## Usage

```bash
cargo run -p oxvg_sch2sym -- symbol.svg output.svg
```

## Example

An example input and output are provided in the `data/` directory.

*   `data/symbol.svg`: A raw SVG converted from a PDF (with transforms and potentially extra whitespace).
*   `data/output.svg`: The processed result, cropped and flattened.

To run the example:

```bash
cargo run -p oxvg_sch2sym -- crates/oxvg_sch2sym/data/symbol.svg crates/oxvg_sch2sym/data/output.svg
```
