use openidea_plugin::mock::MockHost;
use openidea_plugin::Plugin;

use openidea_plugin_oi_camelcase::OiCamelCase;

fn cycle(plugin: &mut OiCamelCase, host: &MockHost) {
    plugin.run_command("cycle", &host.invocation(), None).expect("cycle should not fail");
}

#[test]
fn converts_the_word_under_the_caret() {
    let host = MockHost::install();
    host.open_editor("/project/A.java", "java", "userName", &[(0, 0, 0, 0)]);
    let mut plugin = OiCamelCase::default();

    cycle(&mut plugin, &host);
    assert_eq!(host.editor_text(), "UserName");

    cycle(&mut plugin, &host);
    assert_eq!(host.editor_text(), "user_name");
}

#[test]
fn converts_a_selection() {
    let host = MockHost::install();
    host.open_editor("/project/A.java", "java", "userName", &[(0, 0, 0, 8)]);
    let mut plugin = OiCamelCase::default();

    cycle(&mut plugin, &host);
    assert_eq!(host.editor_text(), "UserName");
}

#[test]
fn converts_multiline_selections_line_by_line() {
    let host = MockHost::install();
    host.open_editor(
        "/project/A.java",
        "java",
        "    user_name\n    createTime",
        &[(0, 0, 1, 14)],
    );
    let mut plugin = OiCamelCase::default();

    cycle(&mut plugin, &host);
    assert_eq!(host.editor_text(), "    USER_NAME\n    CreateTime");
}

#[test]
fn leaves_code_lines_and_cjk_alone() {
    let host = MockHost::install();
    host.open_editor("/project/A.java", "java", "user_name;", &[(0, 0, 0, 10)]);
    let mut plugin = OiCamelCase::default();

    cycle(&mut plugin, &host);
    assert_eq!(host.editor_text(), "user_name;");
    assert!(host.logs().iter().any(|(_, message)| message.contains("left 1 line(s) unchanged")));

    let cjk = MockHost::install();
    cjk.open_editor("/project/B.java", "java", "用户Name", &[(0, 0, 0, 6)]);
    cycle(&mut plugin, &cjk);
    assert_eq!(cjk.editor_text(), "用户Name");
}

#[test]
fn walks_the_three_digit_modes() {
    let host = MockHost::install();
    host.open_editor("/project/A.java", "java", "user2Name", &[(0, 0, 0, 0)]);
    let mut plugin = OiCamelCase::default();

    cycle(&mut plugin, &host);
    assert_eq!(host.editor_text(), "User2Name");

    cycle(&mut plugin, &host);
    assert_eq!(host.editor_text(), "user_2_name");

    cycle(&mut plugin, &host);
    assert_eq!(host.editor_text(), "user2_name");

    cycle(&mut plugin, &host);
    assert_eq!(host.editor_text(), "user_2name");

    cycle(&mut plugin, &host);
    assert_eq!(host.editor_text(), "USER_2_NAME");
}

#[test]
fn handles_multiple_cursors() {
    let host = MockHost::install();
    host.open_editor(
        "/project/A.java",
        "java",
        "user_name createTime",
        &[(0, 0, 0, 9), (0, 10, 0, 20)],
    );
    let mut plugin = OiCamelCase::default();

    cycle(&mut plugin, &host);
    assert_eq!(host.editor_text(), "USER_NAME CreateTime");
}

#[test]
fn handles_overlapping_cursors_once() {
    let host = MockHost::install();
    host.open_editor("/project/A.java", "java", "userName", &[(0, 0, 0, 0), (0, 2, 0, 2)]);
    let mut plugin = OiCamelCase::default();

    cycle(&mut plugin, &host);
    assert_eq!(host.editor_text(), "UserName");
}

#[test]
fn caret_on_a_dot_does_not_join_a_qualified_name() {
    let host = MockHost::install();
    host.open_editor("/project/A.java", "java", "foo.bar", &[(0, 5, 0, 5)]);
    let mut plugin = OiCamelCase::default();

    cycle(&mut plugin, &host);
    assert_eq!(host.editor_text(), "foo.Bar");
}

#[test]
fn pure_digits_and_empty_editors_are_no_ops() {
    let host = MockHost::install();
    host.open_editor("/project/A.java", "java", "123", &[(0, 0, 0, 0)]);
    let mut plugin = OiCamelCase::default();

    cycle(&mut plugin, &host);
    assert_eq!(host.editor_text(), "123");

    let empty = MockHost::install();
    cycle(&mut plugin, &empty);
    assert!(empty.logs().iter().any(|(_, message)| message.contains("no editor is focused")));
}
