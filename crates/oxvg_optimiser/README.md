# OXVG Optimiser

The OXVG optimiser is a high-performance SVG optimisation library and tool, inspired by SVGO. It reduces the file size of SVG images by removing redundant information, simplifying paths, and merging duplicate elements.

## Usage

### As a CLI Tool

The optimiser is integrated into the `oxvg` CLI.

```bash
# Optimise a single file
oxvg optimise input.svg -o output.svg

# Optimise a directory recursively
oxvg optimise ./icons --recursive --output ./optimised-icons

# Use a specific configuration file
oxvg optimise input.svg --config oxvg.json
```

#### CLI Options

- `-o, --output <PATH>`: Write output to file or directory.
- `-c, --config <PATH>`: Path to configuration file (JSON).
- `-r, --recursive`: Recursively optimise directories.
- `--multipass`: Run plugins multiple times (not yet fully exposed in CLI flags but typically standard in optimisers).
- `--pretty`: Pretty-print the output.

### As a Rust Library

Add `oxvg_optimiser` and `oxvg_ast` to your `Cargo.toml`.

```rust
use oxvg_ast::{
    parse::roxmltree::parse,
    serialize::Node,
    visitor::Info,
};
use oxvg_optimiser::Jobs;

let svg_data = r#"<svg>...</svg>"#;

let result = parse(svg_data, |dom, allocator| {
    // Initialize default optimisation jobs
    let jobs = Jobs::default();
    
    // Run optimisation
    jobs.run(dom, &Info::new(allocator)).unwrap();
    
    // Serialize back to string
    dom.serialize().unwrap()
}).unwrap();

println!("{}", result);
```

## Configuration

You can configure the optimiser using a JSON file or by constructing the `Jobs` struct programmatically.

### Default Preset

The default preset enables a balanced set of optimizations that are generally safe and effective.

### Safe Preset

The `safe` preset (`Extends::Safe`) is conservative and prioritizes correctness over maximum size reduction.

### Available Jobs

The optimiser includes many jobs (plugins) to target specific SVG features:

- `remove_doctype`: Removes DOCTYPE declaration.
- `remove_xml_proc_inst`: Removes XML processing instructions.
- `remove_comments`: Removes comments.
- `remove_metadata`: Removes `<metadata>`.
- `cleanup_ids`: Removes unused IDs and minifies used ones.
- `convert_colors`: Minifies color values (e.g., `#ffffff` to `#fff`).
- `convert_path_data`: Optimizes path data (absolute to relative, precision, etc.).
- `reuse_paths`: Replaces duplicate paths with `<use>` references (highly effective for repeated icons/patterns).
- `remove_xlink`: Converts legacy `xlink:href` to modern `href`.
- And many more...

## Performance

OXVG is designed for speed, written in Rust, and can be significantly faster than JavaScript-based alternatives for large batch processing.
