//! The Markdown of a message as blocks that the shell draws. It comes from someone else: nothing of
//! theirs reaches the shell as markup, and no picture is loaded from another place.

use macdots_proto::chat::{Block, BlockKind};
use pulldown_cmark::{CodeBlockKind, Event, Options, Parser, Tag, TagEnd, TextMergeStream};

const DEEPEST: usize = 6;

#[derive(Default)]
struct Reader {
    blocks: Vec<Block>,
    /// Of the block that is being read.
    html: String,
    heading: u8,
    quote: u8,
    /// The number of the next one, or nothing if they have none.
    lists: Vec<Option<u64>>,
    marker: String,
    /// The language and the text.
    code: Option<(String, String)>,
    rows: Vec<Vec<String>>,
    links: Vec<bool>,
    in_table: bool,
}

pub fn blocks(text: &str) -> Vec<Block> {
    let options = Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TABLES
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_GFM;
    let mut reader = Reader::default();
    for event in TextMergeStream::new(Parser::new_ext(text, options)) {
        reader.read(event);
    }
    reader.flush();
    reader.blocks
}

impl Reader {
    fn read(&mut self, event: Event) {
        match event {
            Event::Start(tag) => self.start(tag),
            Event::End(tag) => self.end(tag),
            Event::Text(text) => match &mut self.code {
                Some((_, code)) => code.push_str(&text),
                None if self.links.is_empty() => self.html.push_str(&linked(&text)),
                None => self.html.push_str(&escaped(&text)),
            },
            Event::Code(text) => {
                let text = escaped(&text);
                self.html += &format!("<code>&nbsp;{text}&nbsp;</code>");
            }
            Event::Html(text)
            | Event::InlineHtml(text)
            | Event::InlineMath(text)
            | Event::DisplayMath(text)
            | Event::FootnoteReference(text) => {
                self.html.push_str(&escaped(&text).replace('\n', "<br>"));
            }
            // As in any chat, a line is a line.
            Event::SoftBreak | Event::HardBreak => self.html.push_str("<br>"),
            Event::Rule => {
                self.flush();
                self.push(BlockKind::Rule);
            }
            Event::TaskListMarker(done) => self.marker = if done { "☑" } else { "☐" }.into(),
        }
    }

    fn start(&mut self, tag: Tag) {
        match tag {
            Tag::Heading { level, .. } => {
                self.flush();
                self.heading = level as u8;
            }
            Tag::BlockQuote(_) => {
                self.flush();
                self.quote = self.quote.saturating_add(1);
            }
            Tag::CodeBlock(kind) => {
                self.flush();
                let language = match &kind {
                    CodeBlockKind::Fenced(info) => info.split_whitespace().next(),
                    CodeBlockKind::Indented => None,
                };
                self.code = Some((language.unwrap_or_default().into(), String::new()));
            }
            Tag::List(first) => {
                self.flush();
                self.lists.push(first);
            }
            Tag::Item => {
                self.flush();
                self.marker = match self.lists.last_mut() {
                    Some(Some(number)) => {
                        let marker = format!("{number}.");
                        *number = number.saturating_add(1);
                        marker
                    }
                    _ => "•".into(),
                };
            }
            Tag::Table(_) => {
                self.flush();
                self.in_table = true;
            }
            Tag::TableHead | Tag::TableRow => self.rows.push(Vec::new()),
            Tag::Emphasis => self.html.push_str("<i>"),
            Tag::Strong => self.html.push_str("<b>"),
            Tag::Strikethrough => self.html.push_str("<s>"),
            Tag::Link { dest_url, .. } | Tag::Image { dest_url, .. } => {
                let safe = safe(&dest_url) && !self.links.contains(&true);
                if safe {
                    self.html += &format!("<a href=\"{}\">", escaped(&dest_url));
                }
                self.links.push(safe);
            }
            _ => {}
        }
    }

    fn end(&mut self, tag: TagEnd) {
        match tag {
            TagEnd::Paragraph | TagEnd::HtmlBlock | TagEnd::Item => self.flush(),
            TagEnd::Heading(_) => {
                self.flush();
                self.heading = 0;
            }
            TagEnd::BlockQuote(_) => {
                self.flush();
                self.quote = self.quote.saturating_sub(1);
            }
            TagEnd::CodeBlock => {
                if let Some((language, code)) = self.code.take() {
                    self.push(BlockKind::Code {
                        language,
                        text: code.trim_end_matches('\n').into(),
                    });
                }
            }
            TagEnd::List(_) => {
                self.flush();
                self.lists.pop();
            }
            TagEnd::TableCell => {
                let cell = std::mem::take(&mut self.html);
                if let Some(row) = self.rows.last_mut() {
                    row.push(cell);
                }
            }
            TagEnd::Table => {
                self.in_table = false;
                let rows = std::mem::take(&mut self.rows);
                self.push(BlockKind::Table { rows });
            }
            TagEnd::Emphasis => self.html.push_str("</i>"),
            TagEnd::Strong => self.html.push_str("</b>"),
            TagEnd::Strikethrough => self.html.push_str("</s>"),
            TagEnd::Link | TagEnd::Image if self.links.pop() == Some(true) => {
                self.html.push_str("</a>");
            }
            _ => {}
        }
    }

    fn flush(&mut self) {
        if !self.html.is_empty() && !self.in_table {
            let html = std::mem::take(&mut self.html);
            self.push(BlockKind::Text {
                html: html.trim_end_matches("<br>").into(),
                heading: self.heading,
            });
        }
    }

    fn push(&mut self, kind: BlockKind) {
        self.blocks.push(Block {
            quote: self.quote.min(DEEPEST as u8),
            indent: self.lists.len().min(DEEPEST) as u8,
            marker: std::mem::take(&mut self.marker),
            kind,
        });
    }
}

/// Neither files of the user nor programs.
fn safe(address: &str) -> bool {
    ["https://", "http://", "mailto:"]
        .iter()
        .any(|start| address.to_lowercase().starts_with(start))
}

/// Addresses written as they are also open.
fn linked(text: &str) -> String {
    let mut html = String::new();
    let mut rest = text;
    while let Some(at) = ["https://", "http://"]
        .iter()
        .filter_map(|start| rest.find(start))
        .min()
    {
        let (before, address) = rest.split_at(at);
        let end = address
            .find(|c: char| c.is_whitespace() || "<>\"".contains(c))
            .unwrap_or(address.len());
        let mut address = &address[..end];
        // What closes the sentence is not part of it, and `)` only if it was opened inside.
        while let Some(last) = address.chars().last() {
            let closes = last == ')' && address.matches(')').count() > address.matches('(').count();
            if !closes && !".,;:!?'*_~".contains(last) {
                break;
            }
            address = &address[..address.len() - last.len_utf8()];
        }
        html += &escaped(before);
        let shown = escaped(address);
        html += &format!("<a href=\"{shown}\">{shown}</a>");
        rest = &rest[at + address.len()..];
    }
    html + &escaped(rest)
}

fn escaped(text: &str) -> String {
    let mut html = String::with_capacity(text.len());
    for letter in text.chars() {
        match letter {
            '&' => html.push_str("&amp;"),
            '<' => html.push_str("&lt;"),
            '>' => html.push_str("&gt;"),
            '"' => html.push_str("&quot;"),
            letter => html.push(letter),
        }
    }
    html
}

#[cfg(test)]
mod tests {
    use super::*;

    fn html(text: &str) -> String {
        let html = |block: Block| match block.kind {
            BlockKind::Text { html, .. } => html,
            other => format!("{other:?}"),
        };
        blocks(text)
            .into_iter()
            .map(html)
            .collect::<Vec<_>>()
            .join("|")
    }

    #[test]
    fn reads_what_is_used_in_a_chat() {
        assert_eq!(
            html("**a** *b* ~~c~~ `x<y`\nother"),
            "<b>a</b> <i>b</i> <s>c</s> <code>&nbsp;x&lt;y&nbsp;</code><br>other"
        );
        let read = blocks(
            "# T\n> q\n> > r\n\n1. a\n2. b\n   - [x] c\n\n```rust\nfn a() {\n    b\n}\n```\n---",
        );
        let seen: Vec<_> = read
            .iter()
            .map(|block| (block.quote, block.indent, block.marker.as_str()))
            .collect();
        assert_eq!(
            seen,
            [
                (0, 0, ""),
                (1, 0, ""),
                (2, 0, ""),
                (0, 1, "1."),
                (0, 1, "2."),
                (0, 2, "☑"),
                (0, 0, ""),
                (0, 0, "")
            ]
        );
        assert_eq!(
            read[6].kind,
            BlockKind::Code {
                language: "rust".into(),
                text: "fn a() {\n    b\n}".into()
            }
        );
        let table = blocks("|a|b|\n|-|-|\n|1|**2**|");
        let rows = vec![
            vec!["a".into(), "b".into()],
            vec!["1".into(), "<b>2</b>".into()],
        ];
        assert_eq!(table[0].kind, BlockKind::Table { rows });
        assert_eq!(table.len(), 1);
        // While it is being written, or badly closed.
        assert_eq!(blocks("```\nopen").len(), 1);
        assert!(blocks("  \n ").is_empty());
    }

    #[test]
    fn addresses_open_without_the_dot() {
        let link = |a: &str| format!("<a href=\"{a}\">{a}</a>");
        assert_eq!(
            html("see https://a.b/c_d_e?x=1. (http://x.y/(z))"),
            format!(
                "see {}. ({})",
                link("https://a.b/c_d_e?x=1"),
                link("http://x.y/(z)")
            )
        );
        assert_eq!(html("[a](https://b.c)"), "<a href=\"https://b.c\">a</a>");
    }

    #[test]
    fn nothing_of_theirs_is_markup() {
        assert_eq!(
            html("<img src=\"http://spy/\"> <b>x</b>"),
            "&lt;img src=&quot;http://spy/&quot;&gt; &lt;b&gt;x&lt;/b&gt;"
        );
        assert_eq!(
            html("<div>\n<script>a</script>\n</div>"),
            "&lt;div&gt;<br>&lt;script&gt;a&lt;/script&gt;<br>&lt;/div&gt;"
        );
        assert_eq!(html("[a](file:///etc/passwd) [b](javascript:x)"), "a b");
        assert_eq!(
            html("![spy](https://a.b/x.png)"),
            "<a href=\"https://a.b/x.png\">spy</a>"
        );
        assert_eq!(
            html("[a](https://b/\"x)"),
            "<a href=\"https://b/&quot;x\">a</a>"
        );
    }
}
