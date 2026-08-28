use regex::Regex;
use scraper::{ElementRef, Html};

lazy_static::lazy_static! {
    static ref MULTI_NEWLINES_RE: Regex = Regex::new(r"\n{3,}").unwrap();
    static ref MULTI_SPACES_RE: Regex = Regex::new(r"[ \t]+").unwrap();
}

pub struct MarkdownExtractor;

impl MarkdownExtractor {
    pub fn to_markdown(html_str: &str) -> String {
        let document = Html::parse_document(html_str);

        let mut output = String::with_capacity(html_str.len() / 2);
        Self::traverse_element(document.root_element(), &mut output);

        let squashed_spaces = MULTI_SPACES_RE.replace_all(&output, " ");
        let result = MULTI_NEWLINES_RE.replace_all(&squashed_spaces, "\n\n");
        result.trim().to_string()
    }

    fn traverse_element(element: ElementRef<'_>, out: &mut String) {
        let tag_name = element.value().name().to_lowercase();

        // Strip non-content and layout noise
        if matches!(
            tag_name.as_str(),
            "script" | "style" | "svg" | "noscript" | "iframe"
        ) {
            return;
        }

        let is_block = matches!(
            tag_name.as_str(),
            "p" | "div"
                | "article"
                | "section"
                | "li"
                | "h1"
                | "h2"
                | "h3"
                | "h4"
                | "h5"
                | "h6"
                | "tr"
        );

        if is_block {
            out.push('\n');
        }

        match tag_name.as_str() {
            "h1" => out.push_str("# "),
            "h2" => out.push_str("## "),
            "h3" => out.push_str("### "),
            "h4" => out.push_str("#### "),
            "h5" => out.push_str("##### "),
            "h6" => out.push_str("###### "),
            "li" => out.push_str("- "),
            _ => {}
        }

        for child in element.children() {
            if let Some(child_el) = ElementRef::wrap(child) {
                Self::traverse_element(child_el, out);
            } else if let Some(text) = child.value().as_text() {
                out.push_str(text);
            }
        }

        if is_block {
            out.push('\n');
        }
    }
}
