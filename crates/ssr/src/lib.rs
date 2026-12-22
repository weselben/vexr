use vexr_view::{Element, Node};

const VOID_ELEMENTS: [&str; 13] = [
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "source", "track",
    "wbr",
];

const RAW_TEXT_ELEMENTS: [&str; 2] = ["script", "style"];

const HTML_BREAKOUT_ELEMENTS: [&str; 44] = [
    "b",
    "big",
    "blockquote",
    "body",
    "br",
    "center",
    "code",
    "dd",
    "div",
    "dl",
    "dt",
    "em",
    "embed",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "head",
    "hr",
    "i",
    "img",
    "li",
    "listing",
    "menu",
    "meta",
    "nobr",
    "ol",
    "p",
    "pre",
    "ruby",
    "s",
    "small",
    "span",
    "strong",
    "strike",
    "sub",
    "sup",
    "table",
    "tt",
    "u",
    "ul",
    "var",
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Namespace {
    Html,
    Svg,
    Mathml,
    HtmlIntegration,
    MathmlTextIntegration,
    MathmlAnnotation,
}

/// Serializes a trusted view tree into HTML.
///
/// This is a serializer, not a sanitizer. It escapes ordinary text and quoted
/// attribute values, but deliberately preserves executable raw-text syntax in
/// `script` and `style`. Callers must not place untrusted data in those
/// contexts and must validate active elements and URL-valued attributes.
pub fn render_html(node: &Node) -> String {
    render_html_in_namespace(node, Namespace::Html)
}

fn render_html_in_namespace(node: &Node, namespace: Namespace) -> String {
    match node {
        Node::Text(value) => escape_html(value),
        Node::Element(element) => render_element(element, namespace),
        Node::Fragment(children) => children
            .iter()
            .map(|child| render_html_in_namespace(child, namespace))
            .collect(),
    }
}

fn render_element(element: &Element, namespace: Namespace) -> String {
    let tag = &element.tag;

    if !is_safe_tag_name(tag) {
        return String::new();
    }
    let effective_namespace = match namespace {
        Namespace::HtmlIntegration => {
            if tag.eq_ignore_ascii_case("svg") {
                Namespace::Svg
            } else if tag.eq_ignore_ascii_case("math") {
                Namespace::Mathml
            } else {
                Namespace::Html
            }
        }
        Namespace::MathmlTextIntegration => {
            if tag.eq_ignore_ascii_case("svg") {
                Namespace::Svg
            } else if tag.eq_ignore_ascii_case("math") || is_mathml_integration_element(tag) {
                Namespace::Mathml
            } else {
                Namespace::Html
            }
        }
        Namespace::MathmlAnnotation => {
            if tag.eq_ignore_ascii_case("svg") {
                Namespace::Svg
            } else {
                Namespace::Mathml
            }
        }
        namespace => namespace,
    };

    let child_namespace = if effective_namespace == Namespace::Html {
        if tag.eq_ignore_ascii_case("svg") {
            Namespace::Svg
        } else if tag.eq_ignore_ascii_case("math") {
            Namespace::Mathml
        } else {
            Namespace::Html
        }
    } else if effective_namespace == Namespace::Svg {
        if is_html_breakout_element(element) {
            Namespace::Html
        } else if is_svg_html_integration_point(tag) {
            Namespace::HtmlIntegration
        } else {
            Namespace::Svg
        }
    } else if effective_namespace == Namespace::Mathml {
        if is_html_breakout_element(element) {
            Namespace::Html
        } else if is_mathml_text_integration_point(element) {
            Namespace::MathmlTextIntegration
        } else if tag.eq_ignore_ascii_case("annotation-xml") {
            if is_html_encoded_annotation_xml(element) {
                Namespace::HtmlIntegration
            } else {
                Namespace::MathmlAnnotation
            }
        } else {
            Namespace::Mathml
        }
    } else {
        effective_namespace
    };

    let attributes = element
        .attributes
        .iter()
        .filter(|attribute| is_safe_attribute_name(&attribute.name))
        .map(|attribute| format!(" {}=\"{}\"", attribute.name, escape_html(&attribute.value)))
        .collect::<String>();

    let breaks_out_to_html = matches!(effective_namespace, Namespace::Svg | Namespace::Mathml)
        && is_html_breakout_element(element);
    let is_html_parse_context = effective_namespace == Namespace::Html || breaks_out_to_html;

    if is_html_parse_context && is_void_element(tag) {
        return format!("<{tag}{attributes}>");
    }

    let is_html_raw_text = effective_namespace == Namespace::Html && is_raw_text_element(tag);
    let content = if is_html_raw_text {
        element
            .children
            .iter()
            .map(|child| render_raw_child(child, child_namespace))
            .collect::<String>()
    } else {
        element
            .children
            .iter()
            .map(|child| render_html_in_namespace(child, child_namespace))
            .collect::<String>()
    };

    let content = if effective_namespace == Namespace::Html && tag.eq_ignore_ascii_case("script") {
        guard_script_double_escape(content, element)
    } else {
        content
    };
    let content = if is_html_raw_text {
        escape_raw_text(&content, tag)
    } else if is_html_parse_context
        && is_newline_sensitive_element(tag)
        && content.starts_with('\n')
    {
        format!("\n{content}")
    } else {
        content
    };

    format!("<{tag}{attributes}>{content}</{tag}>")
}

fn is_safe_tag_name(tag: &str) -> bool {
    let mut characters = tag.chars();
    let first = characters.next();

    matches!(first, Some(first) if first.is_alphabetic())
        && tag.chars().all(|character| {
            character.is_alphanumeric() || matches!(character, '-' | '_' | ':' | '.')
        })
}

fn is_safe_attribute_name(name: &str) -> bool {
    let mut characters = name.chars();
    let first = characters.next();

    matches!(first, Some(first) if first.is_alphabetic() || first == '_')
        && name.chars().all(|character| {
            character.is_alphanumeric() || matches!(character, '-' | '_' | ':' | '.')
        })
}

fn is_void_element(tag: &str) -> bool {
    VOID_ELEMENTS
        .iter()
        .any(|candidate| candidate.eq_ignore_ascii_case(tag))
}

fn is_raw_text_element(tag: &str) -> bool {
    RAW_TEXT_ELEMENTS
        .iter()
        .any(|candidate| candidate.eq_ignore_ascii_case(tag))
}

fn is_newline_sensitive_element(tag: &str) -> bool {
    ["textarea", "pre", "listing"]
        .iter()
        .any(|candidate| candidate.eq_ignore_ascii_case(tag))
}

fn is_svg_html_integration_point(tag: &str) -> bool {
    ["foreignObject", "desc", "title"]
        .iter()
        .any(|candidate| candidate.eq_ignore_ascii_case(tag))
}

fn is_html_breakout_element(element: &Element) -> bool {
    if HTML_BREAKOUT_ELEMENTS
        .iter()
        .any(|candidate| element.tag.eq_ignore_ascii_case(candidate))
    {
        return true;
    }

    element.tag.eq_ignore_ascii_case("font")
        && element.attributes.iter().any(|attribute| {
            ["color", "face", "size"]
                .iter()
                .any(|name| attribute.name.eq_ignore_ascii_case(name))
        })
}

fn is_mathml_integration_element(tag: &str) -> bool {
    ["mglyph", "malignmark"]
        .iter()
        .any(|candidate| candidate.eq_ignore_ascii_case(tag))
}

fn is_mathml_text_integration_point(element: &Element) -> bool {
    ["mi", "mo", "mn", "ms", "mtext"]
        .iter()
        .any(|candidate| element.tag.eq_ignore_ascii_case(candidate))
}

fn is_html_encoded_annotation_xml(element: &Element) -> bool {
    element
        .attributes
        .iter()
        .find(|attribute| attribute.name.eq_ignore_ascii_case("encoding"))
        .is_some_and(|attribute| {
            attribute.value.eq_ignore_ascii_case("text/html")
                || attribute
                    .value
                    .eq_ignore_ascii_case("application/xhtml+xml")
        })
}

fn render_raw_child(node: &Node, namespace: Namespace) -> String {
    match node {
        Node::Text(value) => value.clone(),
        Node::Fragment(children) => children
            .iter()
            .map(|child| render_raw_child(child, namespace))
            .collect(),
        other => render_html_in_namespace(other, namespace),
    }
}

fn guard_script_double_escape(content: String, element: &Element) -> String {
    if is_json_script(element) {
        return content.replace('<', "\\u003c");
    }

    if contains_ascii_case_insensitive(&content, "<!--")
        && contains_ascii_case_insensitive(&content, "<script")
    {
        return format!("{content}/*-->*/");
    }

    content
}

fn is_json_script(element: &Element) -> bool {
    element
        .attributes
        .iter()
        .find(|attribute| attribute.name.eq_ignore_ascii_case("type"))
        .is_some_and(|attribute| is_json_type(&attribute.value))
}

fn is_json_type(value: &str) -> bool {
    let trimmed = value.trim();

    trimmed.eq_ignore_ascii_case("application/json")
        || trimmed.eq_ignore_ascii_case("application/ld+json")
        || trimmed.eq_ignore_ascii_case("application/importmap+json")
        || value.eq_ignore_ascii_case("importmap")
        || value.eq_ignore_ascii_case("speculationrules")
}

fn escape_raw_text(value: &str, tag: &str) -> String {
    let mut result = String::with_capacity(value.len());
    let mut remaining = value;

    while let Some(index) = remaining.find("</") {
        let after_marker = &remaining[index + 2..];

        if starts_with_ascii_case_insensitive(after_marker, tag) {
            result.push_str(&remaining[..index]);
            result.push_str("<\\/");
            remaining = after_marker;
        } else {
            result.push_str(&remaining[..index + 2]);
            remaining = after_marker;
        }
    }

    result.push_str(remaining);
    result
}

fn starts_with_ascii_case_insensitive(value: &str, prefix: &str) -> bool {
    value
        .as_bytes()
        .iter()
        .zip(prefix.as_bytes())
        .all(|(value, prefix)| value.eq_ignore_ascii_case(prefix))
}

fn contains_ascii_case_insensitive(value: &str, needle: &str) -> bool {
    let value = value.to_ascii_lowercase();
    let needle = needle.to_ascii_lowercase();
    value.contains(&needle)
}

fn escape_html(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use vexr_view::Attribute;

    fn element(tag: &str, children: Vec<Node>) -> Node {
        Node::Element(Element {
            tag: tag.to_owned(),
            attributes: Vec::new(),
            children,
        })
    }

    fn attribute(name: &str, value: &str) -> Attribute {
        Attribute {
            name: name.to_owned(),
            value: value.to_owned(),
        }
    }

    #[test]
    fn renders_nested_html() {
        let node = Node::Element(Element {
            tag: "div".to_owned(),
            attributes: vec![attribute("class", "card")],
            children: vec![Node::text("hello")],
        });

        assert_eq!(render_html(&node), "<div class=\"card\">hello</div>");
    }

    #[test]
    fn omits_elements_with_unsafe_tag_names() {
        let node = element("img src=x onerror=alert(1)", Vec::new());

        assert_eq!(render_html(&node), "");
    }

    #[test]
    fn omits_attributes_with_unsafe_names() {
        let node = Node::Element(Element {
            tag: "div".to_owned(),
            attributes: vec![attribute("onclick onload=\"unsafe\"", "alert(1)")],
            children: Vec::new(),
        });

        assert_eq!(render_html(&node), "<div></div>");
    }

    #[test]
    fn escapes_text_and_attribute_values() {
        let node = Node::Element(Element {
            tag: "div".to_owned(),
            attributes: vec![attribute("title", "\" onmouseover=\"alert(1)")],
            children: vec![Node::text("<b>danger</b>")],
        });

        assert_eq!(
            render_html(&node),
            "<div title=\"&quot; onmouseover=&quot;alert(1)\">&lt;b&gt;danger&lt;/b&gt;</div>"
        );
    }

    #[test]
    fn omits_void_element_end_tags() {
        assert_eq!(render_html(&Node::element("br")), "<br>");
    }

    #[test]
    fn matches_void_elements_case_insensitively() {
        assert_eq!(render_html(&Node::element("BR")), "<BR>");
    }

    #[test]
    fn preserves_valid_unicode_names() {
        let node = Node::Element(Element {
            tag: "math-α".to_owned(),
            attributes: vec![attribute("data-état", "ready")],
            children: Vec::new(),
        });

        assert_eq!(render_html(&node), "<math-α data-état=\"ready\"></math-α>");
    }

    #[test]
    fn uses_the_first_type_attribute_for_script_data() {
        let mut node = element("script", vec![Node::text("const x = \"ready\";")]);

        if let Node::Element(ref mut element) = node {
            element.attributes = vec![
                attribute("type", "text/javascript"),
                attribute("type", "application/json"),
            ];
        }

        assert_eq!(
            render_html(&node),
            "<script type=\"text/javascript\" type=\"application/json\">const x = \"ready\";</script>"
        );
    }

    #[test]
    fn preserves_import_map_syntax() {
        let mut node = element(
            "script",
            vec![Node::text(r#"{"imports":{"x":"<script <!--"}}"#)],
        );

        if let Node::Element(ref mut element) = node {
            element.attributes = vec![attribute("type", "application/importmap+json")];
        }

        assert_eq!(
            render_html(&node),
            "<script type=\"application/importmap+json\">{\"imports\":{\"x\":\"\\u003cscript \\u003c!--\"}}</script>"
        );
    }

    #[test]
    fn keeps_spaced_import_map_types_as_data_blocks() {
        let mut node = element("script", vec![Node::text("a<b")]);

        if let Node::Element(ref mut element) = node {
            element.attributes = vec![attribute("type", " importmap ")];
        }

        assert_eq!(
            render_html(&node),
            "<script type=\" importmap \">a<b</script>"
        );
    }

    #[test]
    fn preserves_bare_import_map_scripts() {
        let mut node = element("script", vec![Node::text(r#"{"x":"<script <!--"}"#)]);

        if let Node::Element(ref mut element) = node {
            element.attributes = vec![attribute("type", "importmap")];
        }

        assert_eq!(
            render_html(&node),
            "<script type=\"importmap\">{\"x\":\"\\u003cscript \\u003c!--\"}</script>"
        );
    }

    #[test]
    fn preserves_json_ld_syntax() {
        let mut node = element("script", vec![Node::text(r#"{"x":"<script <!--"}"#)]);

        if let Node::Element(ref mut element) = node {
            element.attributes = vec![attribute("type", "application/ld+json")];
        }

        assert_eq!(
            render_html(&node),
            "<script type=\"application/ld+json\">{\"x\":\"\\u003cscript \\u003c!--\"}</script>"
        );
    }

    #[test]
    fn preserves_script_text_semantics() {
        let node = element("script", vec![Node::text("const x = \"ready\";")]);

        assert_eq!(render_html(&node), "<script>const x = \"ready\";</script>");
    }

    #[test]
    fn preserves_style_text_semantics() {
        let node = element("style", vec![Node::text("a:before { content: \"/\"; }")]);

        assert_eq!(
            render_html(&node),
            "<style>a:before { content: \"/\"; }</style>"
        );
    }

    #[test]
    fn renders_fragment_text_as_raw_text() {
        let node = element("script", vec![Node::fragment(vec![Node::text("a && b")])]);

        assert_eq!(render_html(&node), "<script>a && b</script>");
    }

    #[test]
    fn escapes_only_the_current_raw_text_closing_tag() {
        let node = element("script", vec![Node::text("a </re/.exec(s)")]);

        assert_eq!(render_html(&node), "<script>a </re/.exec(s)</script>");
    }

    #[test]
    fn escapes_closing_tags_split_across_children() {
        let node = element(
            "script",
            vec![
                Node::text("<"),
                Node::text("/script><img src=x onerror=alert(1)>"),
            ],
        );

        assert_eq!(
            render_html(&node),
            "<script><\\/script><img src=x onerror=alert(1)></script>"
        );
    }

    #[test]
    fn escapes_svg_script_text() {
        let node = element(
            "svg",
            vec![element(
                "script",
                vec![Node::text("<img src=x onerror=alert(1)>")],
            )],
        );

        assert_eq!(
            render_html(&node),
            "<svg><script>&lt;img src=x onerror=alert(1)&gt;</script></svg>"
        );
    }

    #[test]
    fn guards_script_double_escape_state() {
        let script = element("script", vec![Node::text("const x = \"<!--<script>\";")]);
        let node = element("div", vec![script, element("p", vec![Node::text("after")])]);

        assert_eq!(
            render_html(&node),
            "<div><script>const x = \"<!--<script>\";/*-->*/</script><p>after</p></div>"
        );
    }

    #[test]
    fn preserves_nested_same_tag_elements() {
        let node = element("div", vec![element("div", vec![Node::text("inner")])]);

        assert_eq!(render_html(&node), "<div><div>inner</div></div>");
    }

    #[test]
    fn escapes_mathml_script_text() {
        let node = element(
            "math",
            vec![element(
                "script",
                vec![Node::text("<img src=x onerror=alert(1)>")],
            )],
        );

        assert_eq!(
            render_html(&node),
            "<math><script>&lt;img src=x onerror=alert(1)&gt;</script></math>"
        );
    }

    #[test]
    fn preserves_scripts_at_mathml_integration_points() {
        let node = element(
            "math",
            vec![element(
                "mtext",
                vec![element("script", vec![Node::text("const x = \"ready\";")])],
            )],
        );

        assert_eq!(
            render_html(&node),
            "<math><mtext><script>const x = \"ready\";</script></mtext></math>"
        );
    }

    #[test]
    fn preserves_scripts_at_annotation_xml_integration_points() {
        let mut annotation = element(
            "annotation-xml",
            vec![element("script", vec![Node::text("const x = \"ready\";")])],
        );

        if let Node::Element(ref mut element) = annotation {
            element.attributes = vec![attribute("encoding", "text/html")];
        }

        let node = element("math", vec![annotation]);

        assert_eq!(
            render_html(&node),
            "<math><annotation-xml encoding=\"text/html\"><script>const x = \"ready\";</script></annotation-xml></math>"
        );
    }

    #[test]
    fn serializes_svg_children_even_for_html_void_names() {
        let node = element(
            "svg",
            vec![element(
                "source",
                vec![element("title", vec![Node::text("art")])],
            )],
        );

        assert_eq!(
            render_html(&node),
            "<svg><source><title>art</title></source></svg>"
        );
    }

    #[test]
    fn treats_svg_html_integration_points_as_html() {
        let script = element("script", vec![Node::text("const x = \"ready\";")]);
        let style = element("style", vec![Node::text("a:before { content: \"/\"; }")]);
        let node = element("svg", vec![element("foreignObject", vec![script, style])]);

        assert_eq!(
            render_html(&node),
            "<svg><foreignObject><script>const x = \"ready\";</script><style>a:before { content: \"/\"; }</style></foreignObject></svg>"
        );
    }

    #[test]
    fn keeps_direct_svg_scripts_escaped() {
        let node = element(
            "svg",
            vec![element("script", vec![Node::text("const x = \"ready\";")])],
        );

        assert_eq!(
            render_html(&node),
            "<svg><script>const x = &quot;ready&quot;;</script></svg>"
        );
    }

    #[test]
    fn treats_svg_desc_and_title_as_html_integration_points() {
        let node = element(
            "svg",
            vec![
                element(
                    "desc",
                    vec![element("script", vec![Node::text("const x = \"ready\";")])],
                ),
                element(
                    "title",
                    vec![element(
                        "style",
                        vec![Node::text("a:before { content: \"/\"; }")],
                    )],
                ),
            ],
        );

        assert_eq!(
            render_html(&node),
            "<svg><desc><script>const x = \"ready\";</script></desc><title><style>a:before { content: \"/\"; }</style></title></svg>"
        );
    }

    #[test]
    fn preserves_json_script_payloads() {
        let script = Node::Element(Element {
            tag: "script".to_owned(),
            attributes: vec![attribute("type", "application/json")],
            children: vec![Node::text("{\"x\":\"<script> <!--\"}")],
        });

        assert_eq!(
            render_html(&script),
            "<script type=\"application/json\">{\"x\":\"\\u003cscript> \\u003c!--\"}</script>"
        );
    }

    #[test]
    fn keeps_json_script_boundaries_and_siblings_parseable() {
        let script = Node::Element(Element {
            tag: "script".to_owned(),
            attributes: vec![attribute("type", "application/json")],
            children: vec![Node::text(r#"{"x":"<!--<script>"}"#.to_owned())],
        });
        let node = element("div", vec![script, element("p", vec![Node::text("after")])]);
        let html = render_html(&node);

        assert_eq!(
            html,
            r#"<div><script type="application/json">{"x":"\u003c!--\u003cscript>"}</script><p>after</p></div>"#
        );

        let opening_tag = "<script type=\"application/json\">";
        let payload_start = html.find(opening_tag).expect("script opening tag") + opening_tag.len();
        let payload_end = html.find("</script>").expect("script closing tag");
        let payload = &html[payload_start..payload_end];

        assert_eq!(
            serde_json::from_str::<serde_json::Value>(payload).unwrap(),
            json!({"x": "<!--<script>"})
        );
        assert!(html.ends_with("</script><p>after</p></div>"));
    }
}
