use robusta_commonmark_java::{
    Arena,
    node::{AbstractVisitor, Delimited, Emphasis, Node, StrongEmphasis},
    parser::Parser,
};

#[derive(Default)]
struct DelimitedVisitor<'a> {
    list: Vec<&'a dyn Delimited<'a>>,
}

impl<'a> AbstractVisitor<'a> for DelimitedVisitor<'a> {
    fn visit_emphasis(&mut self, _node: &'a Node<'a>, emphasis: &'a Emphasis<'a>) {
        self.list.push(emphasis);
    }

    fn visit_strong_emphasis(
        &mut self,
        _node: &'a Node<'a>,
        strong_emphasis: &'a StrongEmphasis<'a>,
    ) {
        self.list.push(strong_emphasis);
    }
}

#[test]
fn emphasis_delimiters() {
    let input = "* *emphasis* \n* **strong** \n* _important_ \n* __CRITICAL__ \n";

    let arena = Arena::new();
    let document = Parser::builder().build().parse(&arena, input);

    let mut visitor = DelimitedVisitor::default();
    document.accept(&mut visitor);

    let delimiters: Vec<_> = visitor
        .list
        .iter()
        .map(|delimited| (delimited.get_opening_delimiter(), delimited.get_closing_delimiter()))
        .collect();
    assert_eq!(
        delimiters,
        [
            (Some("*"), Some("*")),
            (Some("**"), Some("**")),
            (Some("_"), Some("_")),
            (Some("__"), Some("__"))
        ]
    );
}
