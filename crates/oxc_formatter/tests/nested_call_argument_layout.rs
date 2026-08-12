use oxc_allocator::Allocator;
use oxc_formatter::{JsFormatOptions, NestedCallArgumentLayout};
use oxc_formatter_core::LineWidth;
use oxc_span::SourceType;

fn format(source: &str, layout: NestedCallArgumentLayout, width: u16) -> String {
    let allocator = Allocator::default();
    let options = JsFormatOptions {
        nested_call_argument_layout: layout,
        line_width: LineWidth::try_from(width).unwrap(),
        ..JsFormatOptions::default()
    };
    oxc_formatter::format(&allocator, source, SourceType::ts(), options)
        .unwrap()
        .print()
        .unwrap()
        .into_code()
}

#[test]
fn nested_call_argument_layout_is_idempotent() {
    let sources = [
        "expect(Predicate.Struct({ odd: hole<Predicate.Predicate<number>>(), true: hole<Predicate.Refinement<boolean, true>>() }))",
        "outer(\n  middle(inner({ one: 1, two: 2, three: 3, four: 4 }))\n)",
        "outer?.(inner?.({ one: 1, two: 2, three: 3, four: 4 }))",
        "new Outer(new Inner({ one: 1, two: 2, three: 3, four: 4 }))",
        "service.method(inner({ one: 1, two: 2, three: 3, four: 4 })).next()",
        "outer<T>(inner<U>({ one: 1, two: 2, three: 3, four: 4 }))",
        "outer(inner({ one: 1, two: 2, three: 3, four: 4 })!)",
        "recursive(middle(inner({ one: 1, two: 2, three: 3, four: 4, five: 5, six: 6 })))",
        "import(inner({ one: 1, two: 2, three: 3, four: 4 }))",
        "outer(\n  inner({ one: 1, two: 2, three: 3, four: 4 }),\n)",
        "outer(/* boundary ( comment */ inner({ one: 1, two: 2, three: 3 }))",
        "callee/* misleading ( */(inner({ one: 1, two: 2, three: 3, four: 4 }))",
        "outer((inner({ one: 1, two: 2, three: 3, four: 4, five: 5, six: 6 })))",
        "outer(\n\ninner({ one: 1, two: 2, three: 3, four: 4, five: 5, six: 6 })\n)",
        "// oxfmt-ignore\nouter(inner({one:1,two:2,three:3,four:4}))",
        "outer(\n  // prettier-ignore\n  inner({one:1,two:2,three:3,four:4})\n)",
    ];

    for layout in [
        NestedCallArgumentLayout::Auto,
        NestedCallArgumentLayout::Hug,
        NestedCallArgumentLayout::Expand,
        NestedCallArgumentLayout::Preserve,
    ] {
        for width in [60, 80, 100] {
            for source in sources {
                let first = format(source, layout, width);
                let second = format(&first, layout, width);
                assert_eq!(second, first, "layout: {layout:?}, width: {width}, source: {source}");
            }
        }
    }
}

#[test]
fn preserve_classifies_all_ecmascript_line_terminators() {
    for line_break in ["\n", "\r\n", "\r", "\u{2028}", "\u{2029}"] {
        let source = format!(
            "outer({line_break}inner({{ one: 1, two: 2, three: 3, four: 4 }}){line_break})"
        );
        let first = format(&source, NestedCallArgumentLayout::Preserve, 60);
        let second = format(&first, NestedCallArgumentLayout::Preserve, 60);
        assert_eq!(second, first, "line break: {line_break:?}");
        assert!(first.starts_with("outer(\n"), "line break: {line_break:?}, output: {first:?}");
    }
}
