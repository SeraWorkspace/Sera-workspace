use super::signature::{Scan, Tag};

pub enum Node<'a> {
    Open(&'a str, Vec<(&'a str, &'a str)>),
    Text(&'a str),
    Script(&'a str),
    Style(&'a str),
}

const RAW: [&str; 2] = ["script", "style"];

fn raw_node<'a>(name: &str, body: &'a str) -> Node<'a> {
    match name {
        "script" => Node::Script(body),
        _ => Node::Style(body),
    }
}

fn skip(scan: &mut Scan, needle: &str) {
    if scan.skip_past(needle).is_err() {
        scan.at = scan.src.len();
    }
}

fn open<'a>(scan: &mut Scan<'a>) -> Option<Tag<'a>> {
    let start = scan.at;

    match scan.tag() {
        Ok(tag) => Some(tag),
        Err(_) => {
            scan.at = start;
            skip(scan, ">");
            None
        }
    }
}

pub fn visit<'a>(html: &'a str, mut each: impl FnMut(Node<'a>)) {
    let mut scan = Scan::new(html);

    while let Some(rel) = scan.rest().find('<') {
        let text = scan.rest()[..rel].trim();

        if !text.is_empty() {
            each(Node::Text(text));
        }

        scan.at += rel + 1;

        let rest = scan.rest();

        if rest.starts_with("!--") {
            skip(&mut scan, "-->");
            continue;
        }

        if rest.starts_with(['!', '?', '/']) {
            skip(&mut scan, ">");
            continue;
        }

        let Some(Tag(name, attrs, closed)) = open(&mut scan) else {
            continue;
        };

        each(Node::Open(name, attrs));

        if RAW.contains(&name) && !closed {
            let body = scan.rest();
            let end = body.find(&format!("</{name}")).unwrap_or(body.len());

            each(raw_node(name, &body[..end]));
            scan.at += end;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(html: &str) -> Vec<String> {
        let mut out = Vec::new();

        visit(html, |node| {
            out.push(match node {
                Node::Open(name, attrs) => format!("<{name} {}>", attrs.len()),
                Node::Text(text) => text.to_string(),
                Node::Script(body) => format!("js:{body}"),
                Node::Style(body) => format!("css:{body}"),
            })
        });

        out
    }

    #[test]
    fn scripts_and_styles_are_handed_over_whole_and_not_parsed_as_markup() {
        let html = "<style>.a>b{}</style><svg w=\"1\"><text>hi</text></svg><script>if(a<b){}</script>";

        assert_eq!(
            names(html),
            ["<style 0>", "css:.a>b{}", "<svg 1>", "<text 0>", "hi", "<script 0>", "js:if(a<b){}"]
        );
    }

    #[test]
    fn a_tag_with_a_bare_attribute_is_skipped_and_the_walk_goes_on() {
        assert_eq!(names("<input disabled><b>x</b>"), ["<b 0>", "x"]);
    }
}
