use clap::Parser;
use std::path::PathBuf;
use poppler::Document;
use cairo::{SvgSurface, Context, SvgUnit};
use std::fs;
use anyhow::{Context as _, Result, bail};

#[derive(Parser)]
#[command(name = "pdf2svg")]
#[command(about = "A simple PDF to SVG converter using Poppler and Cairo (Rust version)", long_about = None)]
struct Cli {
    /// Input PDF file
    input: PathBuf,

    /// Output SVG file
    output: String,

    /// Page number (1-based) or "all"
    #[arg(default_value = "1")]
    page: String,

    /// Remove text elements from the output
    #[arg(long)]
    no_text: bool,
}

fn remove_text_nodes(src: &str) -> String {
    let mut res = String::with_capacity(src.len());
    let mut cursor = 0;
    
    while let Some(start) = src[cursor..].find('<') {
        let abs_start = cursor + start;
        res.push_str(&src[cursor..abs_start]);
        
        let rest = &src[abs_start..];
        
        if rest.starts_with("<!--") {
             if let Some(end_comment) = rest.find("-->") {
                 let abs_end = abs_start + end_comment + 3;
                 res.push_str(&src[abs_start..=abs_end]);
                 cursor = abs_end + 1;
                 continue;
             }
        }

        let mut tag_end = 0;
        let mut in_quote = false;
        let mut quote_char = b'\0';
        let mut found_end = false;
        
        for (i, &b) in rest.as_bytes().iter().enumerate() {
            if in_quote {
                if b == quote_char {
                    in_quote = false;
                }
            } else {
                if b == b'"' || b == b'\'' {
                    in_quote = true;
                    quote_char = b;
                } else if b == b'>' {
                    tag_end = i;
                    found_end = true;
                    break;
                }
            }
        }
        
        if !found_end {
            res.push_str(rest);
            return res;
        }
        
        let tag_content_str = &rest[..=tag_end];
        let mut name_end = 1;
        while name_end < tag_content_str.len() {
            let b = tag_content_str.as_bytes()[name_end];
             if b.is_ascii_whitespace() || b == b'>' || b == b'/' {
                break;
            }
            name_end += 1;
        }
        let tag_name = &tag_content_str[1..name_end];
        
        let is_text_tag = tag_name == "text" || tag_name == "tspan" || tag_name == "textPath";
        let is_glyph_use = tag_name == "use" && tag_content_str.contains("#glyph-");
        
        if is_text_tag || is_glyph_use {
            if tag_content_str.ends_with("/>") {
                cursor = abs_start + tag_end + 1;
            } else {
                let close_tag = format!("</{}>", tag_name);
                if let Some(close_idx) = rest.find(&close_tag) {
                    cursor = abs_start + close_idx + close_tag.len();
                } else {
                    cursor = abs_start + tag_end + 1;
                }
            }
        } else {
            res.push_str(tag_content_str);
            cursor = abs_start + tag_end + 1;
        }
    }
    res
}

fn convert_page(document: &Document, page_idx: i32, output_path: &str, no_text: bool) -> Result<()> {
    if page_idx < 0 || page_idx >= document.n_pages() {
         bail!("Page {} does not exist (total pages: {})", page_idx + 1, document.n_pages());
    }

    let page = document.page(page_idx).context("Failed to get page")?;
    let (width, height) = page.size();

    {
        let mut surface = SvgSurface::new(width, height, Some(output_path))
            .context("Failed to create SVG surface")?;
        surface.set_document_unit(SvgUnit::Pt);
        let context = Context::new(&surface).context("Failed to create Cairo context")?;
        page.render_for_printing(&context);
        surface.flush();
        surface.finish();
    }

    if no_text {
        let content = fs::read_to_string(output_path).context("Failed to read generated SVG")?;
        let new_content = remove_text_nodes(&content);
        fs::write(output_path, new_content).context("Failed to write modified SVG")?;
    }

    Ok(())
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let abs_input = fs::canonicalize(&cli.input)
        .context(format!("Failed to find input file: {:?}", cli.input))?;
    let input_uri = format!("file://{}", abs_input.to_string_lossy());

    let document = Document::from_file(&input_uri, None)
        .context("Failed to open PDF document")?;

    if cli.page == "all" {
        let page_count = document.n_pages();
        for i in 0..page_count {
            let page_num = i + 1;
            let current_output = if cli.output.contains("%d") {
                cli.output.replace("%d", &page_num.to_string())
            } else {
                 cli.output.clone()
            };
            convert_page(&document, i, &current_output, cli.no_text)?;
        }
    } else {
        let page_num: i32 = cli.page.parse().context("Invalid page number")?;
        convert_page(&document, page_num - 1, &cli.output, cli.no_text)?;
    }

    Ok(())
}