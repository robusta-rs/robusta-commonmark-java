use crate::common::assert_rendering;

#[test]
fn atx_heading_start() {
    assert_rendering("# test", "<h1>test</h1>\n");
    assert_rendering("###### test", "<h6>test</h6>\n");
    assert_rendering("####### test", "<p>####### test</p>\n");
    assert_rendering("#test", "<p>#test</p>\n");
    assert_rendering("#", "<h1></h1>\n");
}

#[test]
fn atx_heading_trailing() {
    assert_rendering("# test #", "<h1>test</h1>\n");
    assert_rendering("# test ###", "<h1>test</h1>\n");
    assert_rendering("# test # ", "<h1>test</h1>\n");
    assert_rendering("# test  ###  ", "<h1>test</h1>\n");
    assert_rendering("# test # #", "<h1>test #</h1>\n");
    assert_rendering("# test#", "<h1>test#</h1>\n");
}

#[test]
fn atx_heading_surrogates() {
    assert_rendering("# \u{1F60A} #", "<h1>\u{1F60A}</h1>\n");
}

#[test]
fn setext_heading_markers() {
    assert_rendering("test\n=", "<h1>test</h1>\n");
    assert_rendering("test\n-", "<h2>test</h2>\n");
    assert_rendering("test\n====", "<h1>test</h1>\n");
    assert_rendering("test\n----", "<h2>test</h2>\n");
    assert_rendering("test\n====   ", "<h1>test</h1>\n");
    assert_rendering("test\n====   =", "<p>test\n====   =</p>\n");
    assert_rendering("test\n=-=", "<p>test\n=-=</p>\n");
    assert_rendering("test\n=---", "<p>test\n=---</p>\n");
    assert_rendering("test\n=a", "<p>test\n=a</p>\n");
}
