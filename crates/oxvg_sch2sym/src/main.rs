use anyhow::{Context, Result};
use clap::Parser;
use oxvg_ast::{
    element::Element,
    get_attribute,
    set_attribute,
    parse::roxmltree::parse,
    serialize::Node,
    visitor::{Info, Visitor},
    xmlwriter::{Indent, Options, Space},
};
use oxvg_collections::{
    attribute::{Attr, uncategorised::ViewBox, presentation::LengthPercentage},
    element::ElementId,
};
use oxvg_optimiser::{Jobs, ApplyTransforms};
use oxvg_path::points::Points;
use std::cell::Cell;
use std::fs;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "oxvg_sch2sym")]
struct Cli {
    input: PathBuf,
    output: PathBuf,
}

struct BBoxVisitor {
    min_x: Cell<f64>,
    min_y: Cell<f64>,
    max_x: Cell<f64>,
    max_y: Cell<f64>,
    found: Cell<bool>,
}

impl<'input, 'arena> Visitor<'input, 'arena> for BBoxVisitor {
    type Error = ();

    fn element(&self, element: &Element<'input, 'arena>, _context: &mut oxvg_ast::visitor::Context<'input, 'arena, '_>) -> Result<(), Self::Error> {
        let qual_name = element.qual_name().unaliased();
        
        if *qual_name == ElementId::Path {
            if let Some(d) = get_attribute!(element, D) {
                 // d is Ref<'_, oxvg_collections::attribute::path::Path<'input>>
                 // We access the inner oxvg_path::Path
                 let path = d.0.clone();
                 let points = Points::from_path(path);
                 if !points.list.is_empty() {
                     self.min_x.set(f64::min(self.min_x.get(), points.min_x));
                     self.min_y.set(f64::min(self.min_y.get(), points.min_y));
                     self.max_x.set(f64::max(self.max_x.get(), points.max_x));
                     self.max_y.set(f64::max(self.max_y.get(), points.max_y));
                     self.found.set(true);
                 }
            }
        }
        Ok(())
    }
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let svg_data = fs::read_to_string(&cli.input).context("Failed to read input file")?;

    let result = parse(&svg_data, |root, allocator| -> Result<String> {
        let info = Info::new(allocator);

        // Optimization
        let mut jobs = Jobs::default();
        // Enable ApplyTransforms to flatten groups/transforms
        jobs.apply_transforms = Some(ApplyTransforms::default());
        // Disable MergePaths to keep paths separate
        jobs.merge_paths = None;
        // Disable ReusePaths to avoid <use> elements
        jobs.reuse_paths = None;
        
        jobs.run(root, &info).map_err(|e| anyhow::anyhow!(e.to_string()))?;

        // Calculate Bounding Box
        let bbox_visitor = BBoxVisitor {
            min_x: Cell::new(f64::INFINITY),
            min_y: Cell::new(f64::INFINITY),
            max_x: Cell::new(f64::NEG_INFINITY),
            max_y: Cell::new(f64::NEG_INFINITY),
            found: Cell::new(false),
        };
        
        // Find the root SVG element
        let mut root_svg = None;
        for child in root.child_nodes_iter() {
            if let Some(el) = Element::new(child) {
                if *el.qual_name().unaliased() == ElementId::Svg {
                    root_svg = Some(el);
                    break;
                }
            }
        }

        if let Some(svg) = root_svg {
             bbox_visitor.start_with_info(&svg, &info, None).ok();
             
             // Update viewBox if paths found
             if bbox_visitor.found.get() {
                 let min_x = bbox_visitor.min_x.get();
                 let min_y = bbox_visitor.min_y.get();
                 let max_x = bbox_visitor.max_x.get();
                 let max_y = bbox_visitor.max_y.get();
                 
                 let width = max_x - min_x;
                 let height = max_y - min_y;
                 
                 let view_box = ViewBox {
                     min_x: min_x as f32, 
                     min_y: min_y as f32,
                     width: width as f32,
                     height: height as f32,
                 };
                 
                 set_attribute!(svg, ViewBox(view_box));
                 
                 // Update width/height
                 svg.set_attribute(Attr::WidthSvg(LengthPercentage::px(width as f32)));
                 svg.set_attribute(Attr::HeightSvg(LengthPercentage::px(height as f32)));
             }
        }

        let options = Options {
            indent: Indent::None,
            trim_whitespace: Space::Default,
            minify: true,
            ..Options::default()
        };
        Ok(root.serialize_with_options(options)?)
    })??;

    fs::write(&cli.output, result).context("Failed to write output file")?;
    Ok(())
}