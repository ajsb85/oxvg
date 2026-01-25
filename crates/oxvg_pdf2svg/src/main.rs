use anyhow::{bail, Context as _, Result};
use cairo::{Context, SvgSurface, SvgUnit};
use clap::Parser;
use oxvg_ast::{
    element::Element,
    node::Ref,
    parse::roxmltree::parse_with_options,
    serialize::Node, // Import Node trait for serialization
    visitor::{Info, PrepareOutcome, Visitor},
    xmlwriter::{Indent, Options, Space},
};
use oxvg_collections::element::ElementId;
use oxvg_optimiser::{ReusePaths, Jobs};
use poppler::Document as PdfDocument;
use roxmltree::ParsingOptions;
use std::fs;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "pdf2svg_oxvg")]
#[command(about = "PDF to SVG converter using Poppler, Cairo and optimized with oxvg", long_about = None)]
struct Cli {
    /// Input PDF file
    input: PathBuf,

    /// Output SVG file
    output: PathBuf,

    /// Page number (1-based)
    #[arg(default_value = "1")]
    page: i32,

    /// Remove all text elements from the SVG
    #[arg(long)]
    remove_text: bool,

    /// Disable the reuse paths optimization job
    #[arg(long)]
    no_reuse_paths: bool,
}

struct RemoveText(bool);

impl<'input, 'arena> Visitor<'input, 'arena> for RemoveText {
    type Error = String; 

    fn prepare(
        &self,
        _document: &Element<'input, 'arena>,
        _context: &mut oxvg_ast::visitor::Context<'input, 'arena, '_>,
    ) -> Result<PrepareOutcome, Self::Error> {
        if self.0 {
            Ok(PrepareOutcome::none)
        } else {
            Ok(PrepareOutcome::skip)
        }
    }

    fn element(
        &self,
        element: &Element<'input, 'arena>,
        _context: &mut oxvg_ast::visitor::Context<'input, 'arena, '_>,
    ) -> Result<(), Self::Error> {
        let qual_name = element.qual_name().unaliased();

        let mut should_remove = matches!(
            qual_name,
            ElementId::Text
                | ElementId::TSpan
                | ElementId::TRef
                | ElementId::TextPath
                | ElementId::AltGlyph
                | ElementId::Glyph
                | ElementId::GlyphRef
        );

        if !should_remove && *qual_name == ElementId::Use {
            use oxvg_ast::get_attribute;
            let is_glyph = get_attribute!(element, Href)
                .map_or(false, |h| h.starts_with("#glyph-"))
                || get_attribute!(element, XLinkHref)
                    .map_or(false, |h| h.starts_with("#glyph-"));

            if is_glyph {
                should_remove = true;
            }
        }

        if should_remove {
            element.remove();
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use oxvg_ast::node::Ref;
    use oxvg_ast::parse::roxmltree::parse;

    #[test]
    fn test_remove_text() -> Result<()> {
        let svg = r##"<svg xmlns="http://www.w3.org/2000/svg">
            <text>Remove me</text>
            <path d="M0 0h10v10H0z"/>
            <use href="#glyph-123"/>
            <use xlink:href="#glyph-456" xmlns:xlink="http://www.w3.org/1999/xlink"/>
            <use href="#other"/>
        </svg>"##;

        let result = parse(svg, |node: Ref, allocator| -> Result<String> {
            let info = Info::new(allocator);
            let remover = RemoveText(true);
            if let Some(element) = Element::new(node) {
                remover
                    .start_with_info(&element, &info, None)
                    .map_err(|e| anyhow::anyhow!(e))?;
            }
            Ok(node.serialize()?)
        })??;

        assert!(!result.contains("<text>"));
        assert!(!result.contains("#glyph-123"));
        assert!(!result.contains("#glyph-456"));
        assert!(result.contains("path"));
        assert!(result.contains("#other"));

        Ok(())
    }
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    // 1. Convert PDF to Raw SVG using Poppler/Cairo
    let abs_input = fs::canonicalize(&cli.input)
        .context(format!("Failed to find input file: {:?}", cli.input))?;
    let input_uri = format!("file://{}", abs_input.to_string_lossy());

    let document = PdfDocument::from_file(&input_uri, None)
        .context("Failed to open PDF document")?;

    let page_idx = cli.page - 1;
    if page_idx < 0 || page_idx >= document.n_pages() {
        bail!("Page {} does not exist (total pages: {})", cli.page, document.n_pages());
    }

    let page = document.page(page_idx).context("Failed to get page")?;
    let (width, height) = page.size();

    let temp_svg_path = std::env::temp_dir().join(format!("oxvg_temp_{}.svg", uuid::Uuid::new_v4()));
    
    // We use a scope to ensure the surface is finished and file is written before reading it back
    {
        let mut surface = SvgSurface::new(width, height, Some(&temp_svg_path))
            .context("Failed to create SVG surface")?;
        surface.set_document_unit(SvgUnit::Pt);
        let context = Context::new(&surface).context("Failed to create Cairo context")?;
        page.render_for_printing(&context);
        surface.flush();
        surface.finish();
    }

    // 2. Parse Raw SVG with oxvg
    let svg_data = fs::read_to_string(&temp_svg_path).context("Failed to read temporary SVG")?;
    // Clean up temp file
    let _ = fs::remove_file(&temp_svg_path);

    let parse_result = parse_with_options(
        &svg_data,
        ParsingOptions {
            allow_dtd: true,
            ..ParsingOptions::default()
        },
        |node: Ref, allocator| -> Result<String> {
            let info = Info::new(allocator);

            // 3. Remove text if requested
            if cli.remove_text {
                let remover = RemoveText(true);
                // Element::new(node) will handle Document node type too (wrapping it)
                // Visitor expects Element.
                if let Some(element) = Element::new(node) {
                     remover.start_with_info(&element, &info, None).map_err(|e| anyhow::anyhow!(e))?;
                }
            }

            // 4. Optimize with oxvg
            let mut jobs = Jobs::default();
            if cli.no_reuse_paths {
                jobs.reuse_paths = Some(ReusePaths(false));
            }
            jobs.run(node, &info).map_err(|e| anyhow::anyhow!(e.to_string()))?;

            // 5. Serialize
            let options = Options {
                indent: Indent::None, 
                trim_whitespace: Space::Default, 
                minify: true,
                ..Options::default()
            };
            Ok(node.serialize_with_options(options)?)
        },
    );

    let svg_string = parse_result.context("Failed to parse SVG")??;

    // 6. Write output
    fs::write(&cli.output, svg_string).context("Failed to write output SVG")?;

    Ok(())
}
