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
fn declaration() {
    // Whitespace is mandatory
    assert_rendering("inline <!FOO>", "<p>inline &lt;!FOO&gt;</p>\n");
    assert_rendering("inline <!FOO >", "<p>inline <!FOO ></p>\n");
    assert_rendering("inline <!FOO 'bar'>", "<p>inline <!FOO 'bar'></p>\n");

    // Lowercase
    assert_rendering("inline <!foo bar>", "<p>inline <!foo bar></p>\n");
}
