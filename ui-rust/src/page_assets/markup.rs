use std::fmt::Write;
macro_rules! tags {($(($variant:ident,$name:literal)),* $(,)?)=>{
    pub enum Tag {$($variant),*}
    impl Tag {fn name(&self)->&'static str {match self {$(Self::$variant=>$name),*}}}
};}
tags![
    (A, "a"),
    (Aside, "aside"),
    (Audio, "audio"),
    (Body, "body"),
    (Button, "button"),
    (Circle, "circle"),
    (Code, "code"),
    (Datalist, "datalist"),
    (Details, "details"),
    (Dialog, "dialog"),
    (Div, "div"),
    (Fieldset, "fieldset"),
    (Footer, "footer"),
    (Form, "form"),
    (H1, "h1"),
    (H2, "h2"),
    (H3, "h3"),
    (Head, "head"),
    (Header, "header"),
    (Html, "html"),
    (I, "i"),
    (Input, "input"),
    (Label, "label"),
    (Legend, "legend"),
    (Li, "li"),
    (Link, "link"),
    (Main, "main"),
    (Meta, "meta"),
    (Nav, "nav"),
    (Ol, "ol"),
    (Option, "option"),
    (P, "p"),
    (Path, "path"),
    (Progress, "progress"),
    (Rect, "rect"),
    (Script, "script"),
    (Section, "section"),
    (Select, "select"),
    (Small, "small"),
    (Span, "span"),
    (Strong, "strong"),
    (Summary, "summary"),
    (Svg, "svg"),
    (Symbol, "symbol"),
    (Table, "table"),
    (Tbody, "tbody"),
    (Textarea, "textarea"),
    (Th, "th"),
    (Thead, "thead"),
    (Title, "title"),
    (Tr, "tr"),
    (Ul, "ul"),
    (Use, "use")
];
pub enum Node {
    Text(&'static str),
    Element(
        Tag,
        &'static [(&'static str, Option<&'static str>)],
        &'static [Node],
    ),
}
fn escape(out: &mut String, value: &str, attribute: bool) {
    for c in value.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' if attribute => out.push_str("&quot;"),
            _ => out.push(c),
        }
    }
}
impl Node {
    pub fn render(&self, out: &mut String) {
        match self {
            Self::Text(value) => escape(out, value, false),
            Self::Element(tag, attributes, children) => {
                let name = tag.name();
                write!(out, "<{name}").unwrap();
                for (key, value) in *attributes {
                    write!(out, " {key}").unwrap();
                    if let Some(value) = value {
                        out.push_str("=\"");
                        escape(out, value, true);
                        out.push('"');
                    }
                }
                out.push('>');
                for child in *children {
                    child.render(out);
                }
                if !matches!(
                    name,
                    "area"
                        | "base"
                        | "br"
                        | "col"
                        | "embed"
                        | "hr"
                        | "img"
                        | "input"
                        | "link"
                        | "meta"
                        | "param"
                        | "source"
                        | "track"
                        | "wbr"
                ) {
                    write!(out, "</{name}>").unwrap();
                }
            }
        }
    }
}
