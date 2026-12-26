//! The lines that images keep, for
//! [`MarkdownExtensions::image_lines`](crate::text::MarkdownExtensions::image_lines).

use std::borrow::Cow;

use markdown::{
    mdast::{self, Node},
    unist::{Point, Position},
};

use super::markdown::marked_run;

const LINE_ENDING: [char; 2] = ['\n', '\r'];
const WHITE_SPACE: [char; 4] = [' ', '\t', '\n', '\r'];

/// The children of a paragraph in `source`, with a hard break where an image
/// starts or ends a line:
///
/// - around an image alone on its line of the source, in place of the soft
///   breaks that would fold into spaces;
/// - before the images that end the paragraph after its text, wherever they
///   were written, as a caption followed by its screenshots.
///
/// A break goes only where the line shows something before it, so none leaves
/// an empty line. What emphasis or a link holds stays as it is.
pub(super) fn break_image_lines<'a>(source: &str, children: &'a [Node]) -> Cow<'a, [Node]> {
    if !children.iter().any(is_image) {
        return Cow::Borrowed(children);
    }

    let trailing = trailing_images_start(children);
    let mut lines = Vec::with_capacity(children.len() + 2);
    let mut at_line_start = true;
    let mut ix = 0;
    while let Some(child) = children.get(ix) {
        if let Some((_, close)) = marked_run(children, ix) {
            lines.extend_from_slice(&children[ix..=close]);
            at_line_start = false;
            ix = close + 1;
            continue;
        }
        if !is_image(child) {
            lines.push(child.clone());
            at_line_start = is_line_break(child) || (at_line_start && !shows(child));
            ix += 1;
            continue;
        }

        let after_line_ending = match ix.checked_sub(1).map(|ix| &children[ix]) {
            Some(Node::Text(text)) => {
                written(source, text).is_some_and(|written| written.ends_with(LINE_ENDING))
            }
            _ => false,
        };
        let next_line = match children.get(ix + 1) {
            Some(Node::Text(text)) => split_line_start(source, text),
            _ => None,
        };
        let owns_line = (at_line_start || after_line_ending)
            && (next_line.is_some() || children.get(ix + 1).is_none_or(is_line_break));

        if !at_line_start && (owns_line || trailing == Some(ix)) {
            let text = lines.pop_if(|last| matches!(last, Node::Text(_)));
            end_line(source, text, child, &mut lines);
        }
        lines.push(child.clone());
        at_line_start = false;
        ix += 1;
        if owns_line && let Some((line_break, rest)) = next_line {
            lines.push(line_break);
            at_line_start = rest.is_none();
            lines.extend(rest);
            ix += 1;
        }
    }
    Cow::Owned(lines)
}

/// Whether `node` is an image, or a link around nothing but one.
fn is_image(node: &Node) -> bool {
    match node {
        Node::Image(_) | Node::ImageReference(_) => true,
        Node::Link(mdast::Link { children, .. })
        | Node::LinkReference(mdast::LinkReference { children, .. }) => {
            matches!(children.as_slice(), [child] if is_image(child))
        }
        _ => false,
    }
}

/// Whether `node` is a hard break or a `<br>`.
fn is_line_break(node: &Node) -> bool {
    match node {
        Node::Break(_) => true,
        Node::Html(html) => is_html_tag(html, "br"),
        _ => false,
    }
}

/// Whether `node` draws anything at the start of a line. White space does not,
/// nor does an HTML comment or a tag, whose content comes as nodes of its own.
fn shows(node: &Node) -> bool {
    match node {
        Node::Text(text) => !is_blank(text),
        Node::Html(html) => is_html_tag(html, "img"),
        _ => true,
    }
}

fn is_html_tag(html: &mdast::Html, name: &str) -> bool {
    html.value.trim().strip_prefix('<').is_some_and(|tag| {
        let end = tag
            .find(|character: char| !character.is_ascii_alphanumeric())
            .unwrap_or(tag.len());
        tag[..end].eq_ignore_ascii_case(name)
    })
}

fn is_blank(text: &mdast::Text) -> bool {
    text.value.trim_matches(WHITE_SPACE).is_empty()
}

/// Where the images that end a paragraph start, when anything else comes
/// before them.
fn trailing_images_start(children: &[Node]) -> Option<usize> {
    let mut start = None;
    for (ix, child) in children.iter().enumerate().rev() {
        match child {
            image if is_image(image) => start = Some(ix),
            Node::Text(text) if is_blank(text) => {}
            line_break if is_line_break(line_break) => {}
            _ => return start,
        }
    }
    None
}

/// What the source holds for `text`. A line ending written as a character
/// reference is in the text but does not end a line of the source.
fn written<'a>(source: &'a str, text: &mdast::Text) -> Option<&'a str> {
    let position = text.position.as_ref()?;
    source.get(position.start.offset..position.end.offset)
}

/// Ends the line before `image` with a hard break, which takes the place of
/// the white space at the end of `text`, the text right before the image.
fn end_line(source: &str, text: Option<Node>, image: &Node, lines: &mut Vec<Node>) {
    let mut position = image
        .position()
        .map(|image| between(&image.start, &image.start));
    if let Some(Node::Text(mut text)) = text {
        let shown = text.value.trim_end_matches(WHITE_SPACE).len();
        text.value.truncate(shown);
        if let Some(written) = written(source, &text)
            && let Some(text_position) = &mut text.position
        {
            let shown = written.trim_end_matches(WHITE_SPACE);
            let end = point_after(&text_position.start, shown);
            position = Some(between(&end, &text_position.end));
            text_position.end = end;
        }
        if !text.value.is_empty() {
            lines.push(Node::Text(text));
        }
    }
    lines.push(Node::Break(mdast::Break { position }));
}

/// Takes the line ending `text` starts with off it, as a hard break, and
/// returns that with the text of the next line, if there is any.
fn split_line_start(source: &str, text: &mdast::Text) -> Option<(Node, Option<Node>)> {
    let value = after_line_ending(&text.value)?;
    let written = written(source, text)?;
    let rest = after_line_ending(written)?;
    let position = text.position.as_ref()?;
    let next = point_after(&position.start, &written[..written.len() - rest.len()]);
    let line_break = Node::Break(mdast::Break {
        position: Some(between(&position.start, &next)),
    });
    let rest = (!value.is_empty()).then(|| {
        Node::Text(mdast::Text {
            value: value.to_string(),
            position: Some(between(&next, &position.end)),
        })
    });
    Some((line_break, rest))
}

/// The white space before a line ending is not in the text the parser gives.
fn after_line_ending(text: &str) -> Option<&str> {
    text.strip_prefix("\r\n")
        .or_else(|| text.strip_prefix(LINE_ENDING))
}

fn between(start: &Point, end: &Point) -> Position {
    Position {
        start: start.clone(),
        end: end.clone(),
    }
}

/// The point `text` ends at, when it starts at `start`.
fn point_after(start: &Point, text: &str) -> Point {
    let line_endings = text
        .split("\r\n")
        .map(|part| part.matches(LINE_ENDING).count() + 1)
        .sum::<usize>()
        - 1;
    let column = match text.rfind(LINE_ENDING) {
        Some(last) => text.len() - last,
        None => start.column + text.len(),
    };
    Point::new(start.line + line_endings, column, start.offset + text.len())
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use gpui::{
        AppContext as _, Bounds, Context, Entity, InteractiveElement as _, IntoElement, Modifiers,
        MouseButton, ParentElement as _, Pixels, Render, Styled as _, TestAppContext,
        VisualTestContext, Window, div, point, px,
    };

    use super::*;
    use crate::text::{
        InlineElement, MarkdownExtensions, MarkdownNode, SelectionFormat, TextView, TextViewState,
        format::markdown::parse,
        markdown_ext::TestInlinePlugin,
        node::{BlockNode, NodeContext, Paragraph},
    };

    fn paragraphs(blocks: &[BlockNode], found: &mut Vec<Paragraph>) {
        for block in blocks {
            match block {
                BlockNode::Paragraph(paragraph)
                | BlockNode::Heading {
                    children: paragraph,
                    ..
                } => found.push(paragraph.clone()),
                BlockNode::Table(table) => {
                    let cells = table.children.iter().flat_map(|row| &row.children);
                    found.extend(cells.map(|cell| cell.children.clone()));
                }
                BlockNode::Blockquote { children, .. }
                | BlockNode::List { children, .. }
                | BlockNode::ListItem { children, .. } => paragraphs(children, found),
                _ => {}
            }
        }
    }

    /// What `source` draws, its images as their URLs in brackets, with an
    /// empty line between two paragraphs.
    fn drawn(source: &str, image_lines: bool) -> String {
        let mut cx = NodeContext {
            markdown_extensions: Arc::new(MarkdownExtensions::default().image_lines(image_lines)),
            ..NodeContext::default()
        };
        let mut found = Vec::new();
        paragraphs(&parse(source, &mut cx).unwrap().blocks, &mut found);
        let text = |paragraph: &Paragraph| -> String {
            let children = paragraph.children.iter();
            children
                .map(|child| match &child.image {
                    Some(image) => format!("[{}]", image.url),
                    None => child.text.to_string(),
                })
                .collect()
        };
        found.iter().map(text).collect::<Vec<_>>().join("\n\n")
    }

    /// Checks what `source` draws with the option on and off, with each line
    /// ending there is.
    #[track_caller]
    fn check(source: &str, on: &str, off: &str) {
        for line_ending in ["\n", "\r\n", "\r"] {
            let source = source.replace('\n', line_ending);
            assert_eq!(drawn(&source, true), on, "on: {source:?}");
            assert_eq!(drawn(&source, false), off, "off: {source:?}");
        }
    }

    #[test]
    fn an_image_alone_on_its_line_keeps_it() {
        check("Label\n![](a)", "Label\n[a]", "Label [a]");
        check("Label\n![](a)\n![](b)", "Label\n[a]\n[b]", "Label [a] [b]");
        check("![](a)\ntext", "[a]\ntext", "[a] text");
        check(
            "one\ntwo\n![](a)\nthree\nfour\n![](b)\nfive",
            "one two\n[a]\nthree four\n[b]\nfive",
            "one two [a] three four [b] five",
        );
        check("**Label**\n![](a)", "Label\n[a]", "Label [a]");
        check("<b>Label</b>\n![](a)\n`x`", "Label\n[a]\nx", "Label [a] x");
        // Two images on one line are neither alone on it.
        check(
            "one\n![](a) ![](b)\ntwo",
            "one [a] [b] two",
            "one [a] [b] two",
        );
        // White space around the line ending goes with it.
        check(
            "Label \t\n  ![](a) \n  text",
            "Label\n[a]\ntext",
            "Label [a] text",
        );
    }

    #[test]
    fn images_that_end_a_paragraph_start_a_line() {
        check("Caption ![](a)", "Caption\n[a]", "Caption [a]");
        check("Caption![](a)", "Caption\n[a]", "Caption[a]");
        check(
            "**Shot** (dark) ![](a) ![](b)",
            "Shot (dark)\n[a] [b]",
            "Shot (dark) [a] [b]",
        );
        check(
            "Caption ![](a)\n![](b)",
            "Caption\n[a]\n[b]",
            "Caption [a] [b]",
        );
        check("**Shot** ![](a)", "Shot\n[a]", "Shot [a]");
        check("`shot`![](a)", "shot\n[a]", "shot[a]");
        check(
            "An ![](a) icon, then ![](b)",
            "An [a] icon, then\n[b]",
            "An [a] icon, then [b]",
        );
    }

    #[test]
    fn an_image_in_a_line_of_text_stays_there() {
        for (source, shown) in [
            ("See ![](a) here", "See [a] here"),
            ("See ![](a)\nhere", "See [a] here"),
            ("See\n![](a) here", "See [a] here"),
            ("See ![](a).", "See [a]."),
            ("**An icon ![](a)**", "An icon [a]"),
            ("*one\n![](a)\ntwo* three", "one [a] two three"),
            ("<b>one\n![](a)\ntwo</b> three", "one [a] two three"),
            ("[one\n![](a)\ntwo](x) three", "one [a] two three"),
            ("no image\nhere", "no image here"),
        ] {
            check(source, shown, shown);
        }
    }

    #[test]
    fn a_link_around_an_image_counts_as_one() {
        check(
            "**Label**\n[![](a)](x)\ntext",
            "Label\n[a]\ntext",
            "Label [a] text",
        );
        check("Caption [![](a)](x)", "Caption\n[a]", "Caption [a]");
        check(
            "Label\n![one][r]\n[![two][r]][r]\n\n[r]: a",
            "Label\n[a]\n[a]",
            "Label [a] [a]",
        );
        // A link that holds more than an image is text.
        check("Label\n[an ![](a)](x)", "Label an [a]", "Label an [a]");
    }

    #[test]
    fn a_line_already_broken_gets_no_second_break() {
        for (source, shown) in [
            ("Label  \n![](a)  \ntext", "Label\n[a]\ntext"),
            ("Label\\\n![](a)\\\ntext", "Label\n[a]\ntext"),
            ("Label<br>\n![](a)<br/>\ntext", "Label\n[a]\ntext"),
            ("Label<br> ![](a)", "Label\n[a]"),
            ("![](a)", "[a]"),
            ("Label\n\n![](a)", "Label\n\n[a]"),
        ] {
            check(source, shown, shown);
        }
        // One side is a hard break, the other a soft one.
        check(
            "Label\n![](a)  \ntext",
            "Label\n[a]\ntext",
            "Label [a]\ntext",
        );
        check(
            "Label  \n![](a)\ntext",
            "Label\n[a]\ntext",
            "Label\n[a] text",
        );
        // An anchor draws nothing for the image to start a line after.
        check("<a id=\"x\"></a>\n![](a)", "[a]", "[a]");
        check("<a id=\"x\"></a>![](a)", "[a]", "[a]");
    }

    #[test]
    fn a_line_ending_written_as_a_reference_is_not_one() {
        assert_eq!(drawn("one&#10;![](a)&#10;two", true), "one [a] two");
    }

    #[test]
    fn quotes_lists_and_footnotes_keep_image_lines_too() {
        check(
            "> Label\n> ![](a)\n> text",
            "Label\n[a]\ntext",
            "Label [a] text",
        );
        check("> Label\n![](a)", "Label\n[a]", "Label [a]");
        check(
            "- Label\n  ![](a)\n- Caption ![](b)",
            "Label\n[a]\n\nCaption\n[b]",
            "Label [a]\n\nCaption [b]",
        );
        check(
            "[^1]: Label\n    ![](a)",
            "[1]: Label\n[a]",
            "[1]: Label [a]",
        );
    }

    #[test]
    fn headings_and_table_cells_keep_images_in_the_line() {
        for (source, shown) in [
            ("# Title ![](a)", "Title [a]"),
            ("Title\n![](a)\n===", "Title [a]"),
            ("| Shot ![](a) |\n| --- |", "Shot [a]"),
        ] {
            check(source, shown, shown);
        }
    }

    #[test]
    fn the_option_is_part_of_the_parser_configuration() {
        let extensions = |image_lines| MarkdownExtensions::default().image_lines(image_lines);
        assert!(extensions(true).has_same_parser_configuration(&extensions(true)));
        assert!(!extensions(true).has_same_parser_configuration(&extensions(false)));
        assert!(extensions(false).has_same_parser_configuration(&MarkdownExtensions::default()));
    }

    #[test]
    fn cut_text_and_breaks_keep_their_place_in_the_source() {
        for (source, expected) in [
            (
                "> one\n> Label \t\n> ![](a) \n> text\n> ![](b)",
                &[
                    "one\n> Label",
                    " \t\n",
                    "![](a)",
                    "\n",
                    "> text",
                    "\n",
                    "![](b)",
                ][..],
            ),
            (
                "Größe\r\n![](a)\r\ntext",
                &["Größe", "\r\n", "![](a)", "\r\n", "text"],
            ),
            ("Caption ![](a)", &["Caption", " ", "![](a)"]),
            ("Caption![](a)", &["Caption", "", "![](a)"]),
            (
                "**x**\n![](a)\n![](b)",
                &["**x**", "\n", "![](a)", "\n", "![](b)"],
            ),
        ] {
            let tree = markdown::to_mdast(source, &markdown::ParseOptions::gfm()).unwrap();
            let mut paragraph = &tree;
            while !matches!(paragraph, Node::Paragraph(_)) {
                paragraph = &paragraph.children().unwrap()[0];
            }
            let children = break_image_lines(source, paragraph.children().unwrap());
            let mut written = Vec::new();
            for child in children.iter() {
                let position = child.position().unwrap();
                for point in [&position.start, &position.end] {
                    let before = source[..point.offset].replace("\r\n", " \n");
                    assert_eq!(point.line, before.matches('\n').count() + 1, "{source:?}");
                    let line = before.rfind('\n').map_or(0, |line_ending| line_ending + 1);
                    assert_eq!(point.column, before.len() - line + 1, "{source:?}");
                }
                written.push(&source[position.start.offset..position.end.offset]);
            }
            assert_eq!(written, expected, "{source:?}");
        }
    }

    struct Root {
        state: Entity<TextViewState>,
        image_lines: bool,
        format: SelectionFormat,
    }

    impl Render for Root {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let image = TestInlinePlugin::new("image")
                .parse_with(|node, _| {
                    let Node::Image(image) = node else {
                        return None;
                    };
                    Some(MarkdownNode::new("image", ()).text(image.alt.clone()))
                })
                .render_with(|node, _, _, _| {
                    let name = node.as_text().to_string();
                    Some(InlineElement::new(
                        div().debug_selector(|| name).w(px(120.)).h(px(80.)),
                    ))
                });
            div().w(px(400.)).child(crate::TextSelectionLayer).child(
                TextView::new(&self.state)
                    .selection_format(self.format)
                    .plugin(image)
                    .markdown_image_lines(self.image_lines),
            )
        }
    }

    /// A window that draws `source`, each image a 120 by 80 box named by its
    /// alternative text, from a state that was parsed without the option, as
    /// one an application keeps is.
    fn window<'a>(
        source: &str,
        image_lines: bool,
        cx: &'a mut TestAppContext,
    ) -> (Entity<Root>, &'a mut VisualTestContext) {
        cx.update(crate::init);
        let (root, cx) = cx.add_window_view(|_, cx| Root {
            state: cx.new(|cx| TextViewState::markdown(source, cx)),
            image_lines,
            format: SelectionFormat::Plain,
        });
        draw(cx);
        (root, cx)
    }

    fn draw(cx: &mut VisualTestContext) {
        for _ in 0..2 {
            cx.run_until_parked();
            cx.update(|window, cx| window.draw(cx).clear(cx));
        }
    }

    fn image(name: &'static str, cx: &mut VisualTestContext) -> Bounds<Pixels> {
        cx.debug_bounds(name)
            .unwrap_or_else(|| panic!("{name} is drawn"))
    }

    #[gpui::test]
    fn images_line_up_at_the_left_edge(cx: &mut TestAppContext) {
        let source = "Before\n![one](a)\n\nAfter the change\n![two](b)\n![three](c)\nEnd";
        let (root, cx) = window(source, true, cx);
        let left = root.read_with(cx, |root, cx| root.state.read(cx).bounds().left());
        let images = ["one", "two", "three"].map(|name| image(name, cx));
        for bounds in &images {
            assert_eq!(bounds.left(), left);
            assert_eq!(bounds.size.width, px(120.));
        }
        assert!(images[1].bottom() <= images[2].top());

        root.update(cx, |root, cx| {
            root.image_lines = false;
            cx.notify();
        });
        draw(cx);
        assert!(image("one", cx).left() > left);
        assert!(image("two", cx).left() > image("one", cx).left());
    }

    #[gpui::test]
    fn images_line_up_while_the_text_streams_in(cx: &mut TestAppContext) {
        let source = "Before\n![one](a)\nThen\n![two](b)";
        let (root, cx) = window("Bef", true, cx);
        for end in 4..=source.len() {
            root.update(cx, |root, cx| {
                root.state
                    .update(cx, |state, cx| state.set_text(&source[..end], cx));
            });
            draw(cx);
            let left = root.read_with(cx, |root, cx| root.state.read(cx).bounds().left());
            for name in ["one", "two"] {
                if let Some(bounds) = cx.debug_bounds(name) {
                    assert_eq!(bounds.left(), left, "{:?}", &source[..end]);
                }
            }
        }
        assert!(image("one", cx).bottom() <= image("two", cx).top());
    }

    #[gpui::test]
    fn a_copy_has_the_label_and_the_image_on_lines_of_their_own(cx: &mut TestAppContext) {
        let source = "Before\n![one](a)\nand ![two](b)";
        let (root, cx) = window(source, true, cx);
        let from = image("one", cx).origin - point(px(0.), px(8.));
        let to = image("two", cx).bottom_right() - point(px(1.), px(1.));
        let (left, none) = (MouseButton::Left, Modifiers::default());
        for (format, expected) in [
            (SelectionFormat::Plain, "Before\none\nand\ntwo"),
            (SelectionFormat::Source, "Before\n![one](a)\nand\n![two](b)"),
        ] {
            root.update(cx, |root, cx| {
                root.format = format;
                cx.notify();
            });
            draw(cx);
            cx.simulate_mouse_down(from, left, none);
            cx.simulate_mouse_move(to, left, none);
            cx.simulate_mouse_up(to, left, none);
            draw(cx);
            let selected = root.read_with(cx, |root, cx| root.state.read(cx).selected_text());
            assert_eq!(selected.trim(), expected);
        }
        root.read_with(cx, |root, cx| {
            let state = root.state.read(cx);
            assert_eq!(state.selected_source_range(), Some(0..source.len()));
            // The text around the breaks is still found where it is written.
            let rendered = state.rendered_text();
            for word in ["Before", "and"] {
                let at = source.find(word).unwrap();
                let range = rendered.range_for_source(at..at + word.len()).unwrap();
                assert_eq!(&rendered.as_str()[range], word);
            }
        });
    }
}
