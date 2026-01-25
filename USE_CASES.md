# Advanced Use Cases for `oxvg`

The `oxvg` library is designed to be modular and composable, allowing developers to build custom SVG processing pipelines beyond what the CLI provides. This document outlines several advanced use cases using the Rust API.

## 1. Programmatic Optimization

You can use the `oxvg_optimiser` crate to run optimization jobs on SVG content programmatically. This is useful for integrating SVG optimization into web servers, build tools, or GUI applications.

### Running Default Optimizations

```rust
use oxvg_ast::{
    parse::roxmltree::parse,
    serialize::{Node as _, Options, Space},
    visitor::Info,
};
use oxvg_optimiser::Jobs;

fn optimize_svg(svg_content: &str) -> anyhow::Result<String> {
    parse(svg_content, |dom, allocator| {
        // Initialize default optimization jobs
        let jobs = Jobs::default();
        
        // Run jobs on the DOM
        jobs.run(dom, &Info::new(allocator))?;
        
        // Serialize back to string with minification options
        Ok(dom.serialize_with_options(Options {
            trim_whitespace: Space::Default,
            minify: true,
            ..Options::default()
        })?)
    })?
}
```

### Custom Job Configuration

You can customize which jobs run and their parameters. For example, adding specific attributes to the root `<svg>` element while disabling other optimizations.

```rust
use std::collections::BTreeMap;
use oxvg_optimiser::{Jobs, AddAttributesToSVGElement};

fn add_custom_attributes(svg_content: &str) -> anyhow::Result<String> {
    use oxvg_ast::{parse::roxmltree::parse, serialize::Node as _, visitor::Info};

    let mut jobs = Jobs::none();
    
    // Configure specific job
    jobs.add_attributes_to_s_v_g_element = Some(AddAttributesToSVGElement {
        attributes: BTreeMap::from([
            ("role".to_string(), "img".to_string()),
            ("aria-hidden".to_string(), "true".to_string()),
        ]),
    });

    parse(svg_content, |dom, allocator| {
        jobs.run(dom, &Info::new(allocator))?;
        Ok(dom.serialize()?)
    })?
}
```

## 2. Linting and Validation

The `oxvg_lint` crate allows you to validate SVGs against a set of rules. You can integrate this into CI/CD pipelines or editors.

### Running Recommended Rules

```rust
use oxvg_lint::{Rules, error::LintingError};
use std::path::PathBuf;

fn lint_svg_file(path: PathBuf, content: &str) {
    let rules = Rules::recommended();
    
    match rules.lint_with_path(content, &path) {
        Ok(_) => println!("No issues found!"),
        Err(LintingError::Reported { .. }) => {
            // Errors are already printed to stderr by default in CLI context,
            // but programmatically you might handle them differently via the returned report.
            println!("Linting issues found.");
        }
        Err(e) => eprintln!("Failed to lint: {}", e),
    }
}
```

### Configuring Rule Severity

You can customize the severity of specific rules.

```rust
use oxvg_lint::{Rules, Severity};

fn custom_lint_rules() -> Rules {
    let mut rules = Rules::recommended();
    
    // Treat unknown attributes as warnings instead of errors
    rules.no_unknown_attributes = Severity::Warn;
    
    // Disable checking for deprecated elements
    rules.no_deprecated = Severity::Off;
    
    rules
}
```

## 3. Path Data Manipulation

The `oxvg_path` crate provides tools for parsing, analyzing, and manipulating SVG path data (`d` attribute).

### Intersection Detection

You can check if two SVG paths intersect, which is useful for graphics editors or collision detection.

```rust
use oxvg_path::{Path, parser::Parse};

fn check_intersection() -> anyhow::Result<bool> {
    let path1 = Path::parse_string("M 10 10 L 50 50")?;
    let path2 = Path::parse_string("M 10 50 L 50 10")?;

    Ok(path1.intersects(&path2))
}
```

### Path Minification

Parse and re-serialize path data to minify it.

```rust
use oxvg_path::{Path, parser::Parse};

fn minify_path(d: &str) -> anyhow::Result<String> {
    let path = Path::parse_string(d)?;
    // string representation of Path is automatically minified
    Ok(path.to_string())
}
```

## 4. Custom AST Transformation

For highly specific requirements, you can implement the `Visitor` trait from `oxvg_ast` to traverse and modify the SVG DOM directly.

### Implementing a Custom Visitor

This example demonstrates a simple visitor that changes the `fill` of all `<rect>` elements to `red`.

```rust
use oxvg_ast::{
    element::Element,
    visitor::{Context, Visitor},
    is_element,
    parse::roxmltree::parse,
    serialize::Node as _,
};
use oxvg_collections::attribute::Attr;

struct RedRects;

impl<'input, 'arena> Visitor<'input, 'arena> for RedRects {
    type Error = ();

    fn element(
        &self,
        element: &Element<'input, 'arena>,
        context: &mut Context<'input, 'arena, '_>,
    ) -> Result<(), Self::Error> {
        // Check if the current element is a <rect>
        if is_element!(element, Rect) {
            // Allocate the new string value in the arena
            let value = context.info.allocator.alloc_str("red");
            
            // Create the attribute (fill="red")
            // Note: In a real scenario, you'd want to handle the attribute ID correctly
            let attr_id = element.parse_attr_id("fill");
            let attr = Attr::new(attr_id, value);
            
            element.set_attribute(attr);
        }
        Ok(())
    }
}

fn apply_red_rects(svg: &str) -> anyhow::Result<String> {
    parse(svg, |dom, allocator| {
        let visitor = RedRects;
        // Run the visitor
        visitor.start(dom, allocator).map_err(|_| anyhow::anyhow!("Visitor failed"))?;
        
        Ok(dom.serialize()?)
    })?
}
```
