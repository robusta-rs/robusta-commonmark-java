use crate::common::assert_rendering;

#[test]
fn comment() {
    assert_rendering("inline <!---->", "<p>inline <!----></p>\n");
    assert_rendering("inline <!-- -> -->", "<p>inline <!-- -> --></p>\n");
    assert_rendering("inline <!-- -- -->", "<p>inline <!-- -- --></p>\n");
    assert_rendering("inline <!-- --->", "<p>inline <!-- ---></p>\n");
    assert_rendering("inline <!-- ---->", "<p>inline <!-- ----></p>\n");
    assert_rendering("inline <!-->-->", "<p>inline <!-->--&gt;</p>\n");
    assert_rendering("inline <!--->-->", "<p>inline <!--->--&gt;</p>\n");
}

#[test]
fn cdata() {
    assert_rendering("inline <![CDATA[]]>", "<p>inline <![CDATA[]]></p>\n");
    assert_rendering("inline <![CDATA[ ] ]] ]]>", "<p>inline <![CDATA[ ] ]] ]]></p>\n");
}

#[test]
fn processing_instruction() {
    assert_rendering("inline <??>", "<p>inline <??></p>\n");
    assert_rendering("inline <?a??>", "<p>inline <?a??></p>\n");
    assert_rendering("inline <?? <?php ?>", "<p>inline <?? <?php ?></p>\n");
}

#[test]
fn after_failed_attempt() {
    // A `<` that doesn't start inline HTML must not stop a later one from being parsed
    assert_rendering("inline <!- <!-- a -->", "<p>inline &lt;!- <!-- a --></p>\n");
    assert_rendering("inline <![x]]> <![CDATA[a]]>", "<p>inline &lt;![x]]&gt; <![CDATA[a]]></p>\n");
    assert_rendering("inline <!1> <!bar baz>", "<p>inline &lt;!1&gt; <!bar baz></p>\n");
}

#[test]
fn unterminated_construct_does_not_affect_later_paragraph() {
    // A scan that reaches the end of the input only says something about the inline snippet it ran in, and a parser is
    // created for each of those
    assert_rendering("x <?a\n\nx <?b?>", "<p>x &lt;?a</p>\n<p>x <?b?></p>\n");
    assert_rendering("x <!--a\n\nx <!--b-->", "<p>x &lt;!--a</p>\n<p>x <!--b--></p>\n");
    assert_rendering(
        "x <![CDATA[a\n\nx <![CDATA[b]]>",
        "<p>x &lt;![CDATA[a</p>\n<p>x <![CDATA[b]]></p>\n",
    );
    assert_rendering("x <!A a\n\nx <!A b>", "<p>x &lt;!A a</p>\n<p>x <!A b></p>\n");
}

#[test]
fn declaration() {
    assert_rendering("inline <!FOO>", "<p>inline <!FOO></p>\n");
    assert_rendering("inline <!FOO >", "<p>inline <!FOO ></p>\n");
    assert_rendering("inline <!FOO 'bar'>", "<p>inline <!FOO 'bar'></p>\n");

    // Lowercase
    assert_rendering("inline <!foo bar>", "<p>inline <!foo bar></p>\n");
    assert_rendering("inline <!foo>", "<p>inline <!foo></p>\n");
}
