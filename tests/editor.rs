use openidea_plugin::Plugin;
use openidea_plugin::mock::MockHost;

use openidea_plugin_oi_camelcase::OiCamelCase;

/// 在当前模拟编辑器中运行命令，宿主拒绝命令时让测试失败。
fn run(plugin: &mut OiCamelCase, host: &MockHost, cmd: &str) {
    plugin
        .run_command(cmd, &host.invocation(), None)
        .expect("command should not fail");
}

#[test]
fn converts_the_word_under_the_caret_forward_and_backward() {
    let host = MockHost::install();
    host.open_editor("/project/A.java", "java", "userName", &[(0, 0, 0, 0)]);
    let mut plugin = OiCamelCase::default();

    run(&mut plugin, &host, "cycle");
    assert_eq!(host.editor_text(), "UserName");

    run(&mut plugin, &host, "cycle");
    assert_eq!(host.editor_text(), "user_name");

    run(&mut plugin, &host, "cycle-backward");
    assert_eq!(host.editor_text(), "UserName");

    run(&mut plugin, &host, "cycle-backward");
    assert_eq!(host.editor_text(), "userName");
}

#[test]
fn converts_a_selection() {
    let host = MockHost::install();
    host.open_editor("/project/A.java", "java", "userName", &[(0, 0, 0, 8)]);
    let mut plugin = OiCamelCase::default();

    run(&mut plugin, &host, "cycle");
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

    run(&mut plugin, &host, "cycle");
    assert_eq!(host.editor_text(), "    USER_NAME\n    CreateTime");
}

#[test]
fn preserves_quotes_and_trailing_punctuation_when_enabled_and_skips_when_disabled() {
    let host = MockHost::install();
    host.open_editor(
        "/project/A.json",
        "json",
        "\"user_name\",",
        &[(0, 0, 0, 12)],
    );
    let mut plugin = OiCamelCase::default();

    run(&mut plugin, &host, "cycle");
    assert_eq!(host.editor_text(), "\"USER_NAME\",");

    // Disable wrapper preservation -> 0.1.0 strict skip behavior.
    let strict = MockHost::install();
    strict.set_setting("preserveWrappers", "false");
    strict.open_editor("/project/A.java", "java", "user_name;", &[(0, 0, 0, 10)]);
    run(&mut plugin, &strict, "cycle");
    assert_eq!(strict.editor_text(), "user_name;");
    assert!(
        strict
            .logs()
            .iter()
            .any(|(_, message)| message.contains("left 1 line(s) unchanged"))
    );
}

#[test]
fn leaves_complex_code_lines_and_cjk_alone() {
    let host = MockHost::install();
    host.open_editor(
        "/project/A.java",
        "java",
        "String user_name = \"a\";",
        &[(0, 0, 0, 23)],
    );
    let mut plugin = OiCamelCase::default();

    run(&mut plugin, &host, "cycle");
    assert_eq!(host.editor_text(), "String user_name = \"a\";");
    assert!(
        host.logs()
            .iter()
            .any(|(_, message)| message.contains("left 1 line(s) unchanged"))
    );

    let cjk = MockHost::install();
    cjk.open_editor("/project/B.java", "java", "用户Name", &[(0, 0, 0, 6)]);
    run(&mut plugin, &cjk, "cycle");
    assert_eq!(cjk.editor_text(), "用户Name");
}

#[test]
fn walks_the_three_digit_modes_by_default_and_respects_fixed_setting() {
    let host = MockHost::install();
    host.open_editor("/project/A.java", "java", "user2Name", &[(0, 0, 0, 0)]);
    let mut plugin = OiCamelCase::default();

    run(&mut plugin, &host, "cycle");
    assert_eq!(host.editor_text(), "User2Name");
    run(&mut plugin, &host, "cycle");
    assert_eq!(host.editor_text(), "user_2_name");
    run(&mut plugin, &host, "cycle");
    assert_eq!(host.editor_text(), "user2_name");
    run(&mut plugin, &host, "cycle");
    assert_eq!(host.editor_text(), "user_2name");
    run(&mut plugin, &host, "cycle");
    assert_eq!(host.editor_text(), "USER_2_NAME");

    // Fixed digit mode = previous -> jumps straight to `user2_name` and `USER2_NAME`.
    let fixed = MockHost::install();
    fixed.set_setting("digitMode", "\"previous\"");
    fixed.open_editor("/project/A.java", "java", "user2Name", &[(0, 0, 0, 0)]);
    run(&mut plugin, &fixed, "cycle");
    assert_eq!(fixed.editor_text(), "User2Name");
    run(&mut plugin, &fixed, "cycle");
    assert_eq!(fixed.editor_text(), "user2_name");
    run(&mut plugin, &fixed, "cycle");
    assert_eq!(fixed.editor_text(), "USER2_NAME");
}

#[test]
fn respects_custom_cycle_styles_and_protected_words_settings() {
    let host = MockHost::install();
    host.set_setting("cycleStyles", r#"["camel", "dot", "title"]"#);
    host.set_setting("protectedWords", r#"["MySQL", "OAuth"]"#);
    host.open_editor("/project/app.yml", "yaml", "mySQLClient", &[(0, 0, 0, 0)]);
    let mut plugin = OiCamelCase::default();

    run(&mut plugin, &host, "cycle");
    assert_eq!(host.editor_text(), "mysql.client");

    // Explicit selection for dot.case / space / title styles.
    host.open_editor("/project/app.yml", "yaml", "mysql.client", &[(0, 0, 0, 12)]);
    run(&mut plugin, &host, "cycle");
    assert_eq!(host.editor_text(), "MySQL Client");
}

#[test]
fn preserves_leading_and_trailing_underscores_by_default() {
    let host = MockHost::install();
    host.open_editor("/project/a.py", "python", "_userName", &[(0, 0, 0, 0)]);
    let mut plugin = OiCamelCase::default();

    run(&mut plugin, &host, "to-snake");
    assert_eq!(host.editor_text(), "_user_name");
}

#[test]
fn language_aware_hyphen_under_caret_defaults_to_auto_and_respects_explicit_always() {
    let mut plugin = OiCamelCase::default();

    // 显式选择 always 的用户仍可把连字符词整体转换。
    let java_always = MockHost::install();
    java_always.set_setting("hyphenInWord", "\"always\"");
    java_always.open_editor("/project/A.java", "java", "user-name", &[(0, 2, 0, 2)]);
    run(&mut plugin, &java_always, "to-camel");
    assert_eq!(java_always.editor_text(), "userName");

    // 未配置时优先保护代码中的减法。
    let java_auto = MockHost::install();
    java_auto.open_editor("/project/A.java", "java", "count-offset", &[(0, 2, 0, 2)]);
    run(&mut plugin, &java_auto, "to-screaming-snake");
    assert_eq!(java_auto.editor_text(), "COUNT-offset");

    // In CSS under `auto`, `-` stays part of the identifier.
    let css = MockHost::install();
    css.set_setting("hyphenInWord", "\"auto\"");
    css.open_editor("/project/a.css", "css", "font-size", &[(0, 2, 0, 2)]);
    run(&mut plugin, &css, "to-camel");
    assert_eq!(css.editor_text(), "fontSize");
}

#[test]
fn direct_style_commands_work_for_all_new_styles() {
    let host = MockHost::install();
    let mut plugin = OiCamelCase::default();

    let cases = [
        ("to-camel", "user_name", "userName"),
        ("to-pascal", "user_name", "UserName"),
        ("to-snake", "userName", "user_name"),
        ("to-screaming-snake", "userName", "USER_NAME"),
        ("to-kebab", "userName", "user-name"),
        ("to-dot", "userName", "user.name"),
        ("to-train", "userName", "User-Name"),
        ("to-space", "userName", "user name"),
        ("to-title", "userName", "User Name"),
    ];

    for (cmd, input, expected) in cases {
        host.open_editor(
            "/project/A.java",
            "java",
            input,
            &[(0, 0, 0, input.len() as u32)],
        );
        run(&mut plugin, &host, cmd);
        assert_eq!(host.editor_text(), expected, "command {cmd} failed");
    }
}

#[test]
fn pick_command_applies_chosen_preview_variant() {
    let host = MockHost::install();
    host.open_editor("/project/A.java", "java", "user2Name", &[(0, 0, 0, 0)]);
    host.answer_next_prompt(Some(&["dot:previous"]));
    let mut plugin = OiCamelCase::default();

    run(&mut plugin, &host, "pick");
    assert_eq!(host.editor_text(), "user2.name");
}

#[test]
fn notify_on_skip_emits_notification_only_when_enabled() {
    let silent = MockHost::install();
    silent.open_editor("/project/A.java", "java", "123", &[(0, 0, 0, 0)]);
    let mut plugin = OiCamelCase::default();
    run(&mut plugin, &silent, "cycle");
    assert!(silent.notifications().is_empty());

    let verbose = MockHost::install();
    verbose.set_setting("notifyOnSkip", "true");
    verbose.open_editor("/project/A.java", "java", "123", &[(0, 0, 0, 0)]);
    run(&mut plugin, &verbose, "cycle");
    assert_eq!(verbose.notifications().len(), 1);
}

#[test]
fn handles_multiple_cursors_and_overlapping_cursors() {
    let host = MockHost::install();
    host.open_editor(
        "/project/A.java",
        "java",
        "user_name createTime",
        &[(0, 0, 0, 9), (0, 10, 0, 20)],
    );
    let mut plugin = OiCamelCase::default();

    run(&mut plugin, &host, "cycle");
    assert_eq!(host.editor_text(), "USER_NAME CreateTime");

    let overlap = MockHost::install();
    overlap.open_editor(
        "/project/A.java",
        "java",
        "userName",
        &[(0, 0, 0, 0), (0, 2, 0, 2)],
    );
    run(&mut plugin, &overlap, "cycle");
    assert_eq!(overlap.editor_text(), "UserName");
}

#[test]
fn caret_on_a_dot_does_not_join_a_qualified_name() {
    let host = MockHost::install();
    host.open_editor("/project/A.java", "java", "foo.bar", &[(0, 5, 0, 5)]);
    let mut plugin = OiCamelCase::default();

    run(&mut plugin, &host, "cycle");
    assert_eq!(host.editor_text(), "foo.Bar");
}

#[test]
fn pure_digits_and_empty_editors_are_no_ops() {
    let host = MockHost::install();
    host.open_editor("/project/A.java", "java", "123", &[(0, 0, 0, 0)]);
    let mut plugin = OiCamelCase::default();

    run(&mut plugin, &host, "cycle");
    assert_eq!(host.editor_text(), "123");

    let empty = MockHost::install();
    run(&mut plugin, &empty, "cycle");
    assert!(
        empty
            .logs()
            .iter()
            .any(|(_, message)| message.contains("no editor is focused"))
    );
}

#[test]
fn caret_after_cjk_characters_uses_utf16_columns_accurately() {
    let host = MockHost::install();
    // "// 用户名 " has 7 UTF-16 code units; `userName` starts at column 7.
    host.open_editor(
        "/project/A.java",
        "java",
        "// 用户名 userName",
        &[(0, 9, 0, 9)],
    );
    let mut plugin = OiCamelCase::default();

    run(&mut plugin, &host, "cycle");
    assert_eq!(host.editor_text(), "// 用户名 UserName");
}

#[test]
fn underscored_identifier_cycles_full_loop_without_getting_stuck() {
    let host = MockHost::install();
    host.open_editor("/project/a.py", "python", "_userName", &[(0, 0, 0, 0)]);
    let mut plugin = OiCamelCase::default();

    // 默认 auto 只在同一位置继续循环刚生成的连字符词。
    let expected = [
        "_UserName",
        "_user_name",
        "_USER_NAME",
        "_user-name",
        "_userName",
    ];
    for exp in expected {
        run(&mut plugin, &host, "cycle");
        assert_eq!(host.editor_text(), exp);
    }
}

#[test]
fn already_matching_target_style_does_not_emit_false_skip_notification() {
    let host = MockHost::install();
    host.set_setting("notifyOnSkip", "true");
    host.open_editor("/project/A.java", "java", "userName", &[(0, 2, 0, 2)]);
    let mut plugin = OiCamelCase::default();

    run(&mut plugin, &host, "to-camel");
    assert_eq!(host.editor_text(), "userName");
    assert!(host.notifications().is_empty());
}

#[test]
fn dismissed_pick_and_malformed_settings_fall_back_safely() {
    let host = MockHost::install();
    host.set_setting("cycleStyles", "not valid json");
    host.set_setting("digitMode", "\"invalid\"");
    host.set_setting("hyphenInWord", "\"invalid\"");
    host.open_editor("/project/A.java", "java", "userName", &[(0, 0, 0, 0)]);
    let mut plugin = OiCamelCase::default();

    // Dismissing pick leaves editor untouched.
    host.answer_next_prompt(None);
    run(&mut plugin, &host, "pick");
    assert_eq!(host.editor_text(), "userName");

    // Malformed settings safely fall back to the defaults.
    run(&mut plugin, &host, "cycle");
    assert_eq!(host.editor_text(), "UserName");

    // Unknown command returns Err.
    assert!(
        plugin
            .run_command("does-not-exist", &host.invocation(), None)
            .is_err()
    );
}

#[test]
fn mixed_multiline_selection_with_crlf_quotes_blanks_and_cjk() {
    let host = MockHost::install();
    let input = "  \"user_name\",\r\n\r\n  中文变量\r\n  int x = 1;\r\n  _createTime;\r\n";
    host.open_editor("/project/A.java", "java", input, &[(0, 0, 5, 0)]);
    let mut plugin = OiCamelCase::default();

    run(&mut plugin, &host, "to-camel");
    assert_eq!(
        host.editor_text(),
        "  \"userName\",\r\n\r\n  中文变量\r\n  int x = 1;\r\n  _createTime;\r\n"
    );

    run(&mut plugin, &host, "to-snake");
    assert_eq!(
        host.editor_text(),
        "  \"user_name\",\r\n\r\n  中文变量\r\n  int x = 1;\r\n  _create_time;\r\n"
    );
}

#[test]
fn mysql_client_in_java_auto_mode_cycles_past_kebab_back_to_camel_and_pascal() {
    let host = MockHost::install();
    host.set_setting("hyphenInWord", "\"auto\"");
    host.set_setting("protectedWords", r#"["MySQL"]"#);
    // Caret sits inside `MySQLClient` in a Java file (auto hyphen mode).
    host.open_editor("/project/Test.java", "java", "MySQLClient", &[(0, 8, 0, 8)]);
    let mut plugin = OiCamelCase::default();

    // Must NOT get stuck at `mysql-client` -> `mysql-CLIENT` even in `auto` mode!
    let expected = [
        "mysql_client",
        "MYSQL_CLIENT",
        "mysql-client",
        "mysqlClient",
        "MySQLClient",
    ];
    for exp in expected {
        run(&mut plugin, &host, "cycle");
        assert_eq!(host.editor_text(), exp);
    }

    // Quoted kebab-case in Java under `auto` also expands as one whole word.
    let quoted = MockHost::install();
    quoted.set_setting("hyphenInWord", "\"auto\"");
    quoted.open_editor(
        "/project/Test.java",
        "java",
        "\"mysql-client\"",
        &[(0, 9, 0, 9)],
    );
    run(&mut plugin, &quoted, "to-camel");
    assert_eq!(quoted.editor_text(), "\"mysqlClient\"");
}

#[test]
fn dropdown_display_labels_in_cycle_styles_setting_work() {
    let host = MockHost::install();
    host.set_setting(
        "cycleStyles",
        r#"["camelCase", "SCREAMING_SNAKE_CASE", "dot.case", "Title Case"]"#,
    );
    host.open_editor("/project/A.java", "java", "userName", &[(0, 0, 0, 8)]);
    let mut plugin = OiCamelCase::default();

    run(&mut plugin, &host, "cycle");
    assert_eq!(host.editor_text(), "USER_NAME");

    host.open_editor("/project/A.java", "java", "USER_NAME", &[(0, 0, 0, 9)]);
    run(&mut plugin, &host, "cycle");
    assert_eq!(host.editor_text(), "user.name");

    // 沿用上一步的版本和范围，手写成员访问表达式不能当成插件生成的 dot.case。
    run(&mut plugin, &host, "cycle");
    assert_eq!(host.editor_text(), "User Name");
}

#[test]
fn caret_and_explicit_selection_do_not_drop_minus_or_decrement_operators() {
    let host = MockHost::install();
    let mut plugin = OiCamelCase::default();
    for (input, col, expected) in [
        ("-userCount", 3, "-user_count"),
        ("count--", 2, "count--"),
        ("userCount--", 5, "user_count--"),
        ("x-y", 2, "x-y"),
        ("0xFF", 2, "0xFF"),
        ("1e-3", 1, "1e-3"),
    ] {
        host.open_editor("Test.java", "java", input, &[(0, col, 0, col)]);
        run(&mut plugin, &host, "to-snake");
        assert_eq!(host.editor_text(), expected);
    }
    for input in ["count--", "-userCount", "x-y", "user--name", "--main-color"] {
        host.open_editor("Test.java", "java", input, &[(0, 0, 0, input.len() as u32)]);
        run(&mut plugin, &host, "cycle");
        assert_eq!(host.editor_text(), input);
    }
    host.open_editor("A.css", "css", "--main-color", &[(0, 5, 0, 5)]);
    run(&mut plugin, &host, "to-camel");
    assert_eq!(host.editor_text(), "--mainColor");
}

#[test]
fn auto_hyphen_memory_is_scoped_to_the_file_version_and_exact_span() {
    let host = MockHost::install();
    let mut plugin = OiCamelCase::default();
    host.set_setting("hyphenInWord", "\"auto\"");
    host.open_editor(
        "B.java",
        "java",
        "countOffset count-offset",
        &[(0, 2, 0, 2)],
    );
    run(&mut plugin, &host, "to-kebab");
    let editor = host.invocation().editor().unwrap();
    let second = openidea_plugin::Position::new(0, 15);
    editor
        .set_selections(&[openidea_plugin::Range::new(second, second)])
        .unwrap();
    run(&mut plugin, &host, "to-snake");
    assert_eq!(host.editor_text(), "count-offset count-offset");

    for (path, same_file) in [("A.java", false), ("B.java", true)] {
        host.open_editor("B.java", "java", "countOffset", &[(0, 2, 0, 2)]);
        run(&mut plugin, &host, "to-kebab");
        if !same_file {
            host.open_editor(path, "java", "count-offset", &[(0, 2, 0, 2)]);
        }
        host.type_in_editor(";");
        run(&mut plugin, &host, "to-snake");
        assert_eq!(host.editor_text(), "count-offset;");
    }
}

#[test]
fn never_does_not_use_quoted_or_recently_produced_hyphen_exceptions() {
    let host = MockHost::install();
    host.set_setting("hyphenInWord", "\"never\"");
    let mut plugin = OiCamelCase::default();
    host.open_editor("Test.java", "java", "\"user-name\"", &[(0, 3, 0, 3)]);
    run(&mut plugin, &host, "to-camel");
    assert_eq!(host.editor_text(), "\"user-name\"");
    host.open_editor("Test.java", "java", "userName", &[(0, 3, 0, 3)]);
    run(&mut plugin, &host, "to-kebab");
    run(&mut plugin, &host, "to-snake");
    assert_eq!(host.editor_text(), "user-name");
}

#[test]
fn caret_cycle_continues_over_generated_dots_and_spaces_in_both_directions() {
    let host = MockHost::install();
    host.set_setting("cycleStyles", r#"["camelCase","dot.case","Title Case"]"#);
    host.open_editor("Test.java", "java", "prefix.userName tail", &[(0, 9, 0, 9)]);
    let mut plugin = OiCamelCase::default();
    for (cmd, expected) in [
        ("cycle", "prefix.user.name tail"),
        ("cycle", "prefix.User Name tail"),
        ("cycle", "prefix.userName tail"),
        ("cycle-backward", "prefix.User Name tail"),
        ("cycle-backward", "prefix.user.name tail"),
        ("cycle-backward", "prefix.userName tail"),
    ] {
        run(&mut plugin, &host, cmd);
        assert_eq!(host.editor_text(), expected);
    }
}

#[test]
fn generated_compound_ranges_follow_earlier_edits_and_utf16_cursors() {
    let host = MockHost::install();
    host.set_setting("cycleStyles", r#"["camelCase","dot.case","space case"]"#);
    host.open_editor(
        "Test.java",
        "java",
        "😀 userName otherName",
        &[(0, 3, 0, 3), (0, 12, 0, 12)],
    );
    let mut plugin = OiCamelCase::default();
    run(&mut plugin, &host, "cycle");
    assert_eq!(host.editor_text(), "😀 user.name other.name");
    let editor = host.invocation().editor().unwrap();
    let positions = [11, 21].map(|col| {
        let at = openidea_plugin::Position::new(0, col);
        openidea_plugin::Range::new(at, at)
    });
    editor.set_selections(&positions).unwrap();
    run(&mut plugin, &host, "cycle");
    assert_eq!(host.editor_text(), "😀 user name other name");
    run(&mut plugin, &host, "cycle");
    assert_eq!(host.editor_text(), "😀 userName otherName");
    assert_eq!(host.editor_version(), 4);
}

#[test]
fn code_expressions_stay_intact_but_explicit_text_and_quoted_names_convert() {
    let mut plugin = OiCamelCase::default();
    let host = MockHost::install();
    host.set_setting(
        "cycleStyles",
        r#"["camelCase","dot.case","space case","snake_case"]"#,
    );
    for input in [
        "return userName;",
        "int userName;",
        "this.userName",
        "foo.bar",
        "userName-offset",
    ] {
        for cmd in ["cycle", "cycle-backward", "to-snake", "pick"] {
            host.open_editor("Test.java", "java", input, &[(0, 0, 0, input.len() as u32)]);
            if cmd == "pick" {
                host.answer_next_prompt(Some(&["snake:split"]));
            }
            run(&mut plugin, &host, cmd);
            assert_eq!(host.editor_text(), input);
            assert_eq!(host.editor_version(), 1);
        }
    }
    for (lang, input, output) in [
        ("java", "\"user.name\";", "\"user_name\";"),
        ("plaintext", "User Name", "user_name"),
        ("properties", "user.name", "user_name"),
    ] {
        host.open_editor("file", lang, input, &[(0, 0, 0, input.len() as u32)]);
        run(&mut plugin, &host, "to-snake");
        assert_eq!(host.editor_text(), output);
    }
}

#[test]
fn caret_and_partial_selection_skip_both_sides_of_mixed_identifiers() {
    let host = MockHost::install();
    let mut plugin = OiCamelCase::default();
    for (text, at, to) in [
        ("用户Name", 3, 3),
        ("userName变量", 3, 3),
        ("用户Name", 2, 6),
        ("e\u{301}Name", 3, 3),
    ] {
        host.open_editor("Test.java", "java", text, &[(0, at, 0, to)]);
        run(&mut plugin, &host, "cycle");
        assert_eq!(host.editor_text(), text);
    }
}

#[test]
fn multi_target_preview_keeps_later_styles_and_digit_choices() {
    for (input, answer, expected) in [
        ("user\ncreatedAt", "snake:split", "user\ncreated_at"),
        ("user\nuser2Name", "snake:previous", "user\nuser2_name"),
        ("user2\ncreated2At", "snake:next", "user_2\ncreated_2at"),
        ("user\ncreatedAt", "title:split", "User\nCreated At"),
    ] {
        let host = MockHost::install();
        let end = input.split_once('\n').unwrap().1.len() as u32;
        host.open_editor("A.java", "java", input, &[(0, 0, 1, end)]);
        host.answer_next_prompt(Some(&[answer]));
        run(&mut OiCamelCase::default(), &host, "pick");
        assert_eq!(host.editor_text(), expected);
        assert_eq!(host.editor_version(), 2);
    }
}

#[test]
fn direct_conversion_preserves_trailing_digit_attachment_unless_fixed() {
    let host = MockHost::install();
    let mut plugin = OiCamelCase::default();
    for (input, cmd, expected) in [
        ("user_name2", "to-snake", "user_name2"),
        ("USER2", "to-screaming-snake", "USER2"),
        ("USER_NAME2", "to-kebab", "user-name2"),
        ("user_name_2", "to-snake", "user_name_2"),
        ("__user_name2__", "to-snake", "__user_name2__"),
    ] {
        host.open_editor("file", "java", input, &[(0, 0, 0, input.len() as u32)]);
        run(&mut plugin, &host, cmd);
        assert_eq!(host.editor_text(), expected);
        assert_eq!(host.editor_version(), if input == expected { 1 } else { 2 });
    }
    host.set_setting("digitMode", "\"split\"");
    host.open_editor("file", "java", "user_name2", &[(0, 0, 0, 10)]);
    run(&mut plugin, &host, "to-snake");
    assert_eq!(host.editor_text(), "user_name_2");
}

#[test]
fn direct_commands_still_protect_unquoted_json_literals() {
    for (language, input, col) in [
        ("json", r#"{"key":true}"#, 8),
        ("jsonc", r#"{"key":1e-3}"#, 8),
        ("json", r#"{"key":false}"#, 8),
        ("json", r#"{"key":null}"#, 8),
    ] {
        let host = MockHost::install();
        host.open_editor("fixture", language, input, &[(0, col, 0, col)]);
        run(&mut OiCamelCase::default(), &host, "to-pascal");
        assert_eq!(host.editor_text(), input);
        assert_eq!(host.editor_version(), 1);
    }
}

#[test]
fn word_commands_allow_keywords_types_and_builtins_under_caret_or_selected() {
    for (language, input, command, expected) in [
        ("java", "return", "to-pascal", "Return"),
        ("rust", "u32", "to-pascal", "U32"),
        ("java", "String", "to-camel", "string"),
        ("javascript", "URL", "cycle", "url"),
        ("python", "OrderError", "to-snake", "order_error"),
        ("python", "list", "cycle", "List"),
        ("python", "__user_name__", "to-camel", "__userName__"),
        ("sql", "count", "cycle", "Count"),
        ("sql", "user", "cycle-backward", "USER"),
    ] {
        for selection in [(0, 1, 0, 1), (0, 0, 0, input.len() as u32)] {
            let host = MockHost::install();
            host.open_editor("fixture", language, input, &[selection]);
            run(&mut OiCamelCase::default(), &host, command);
            assert_eq!(host.editor_text(), expected, "{language} {selection:?}");
            assert_eq!(host.editor_version(), 2);
        }
    }
}

#[test]
fn invalid_utf16_endpoint_does_not_modify_an_adjacent_identifier() {
    for selection in [(0, 1, 0, 1), (0, 3, 0, 200), (0, 0, 8, 0)] {
        let host = MockHost::install();
        host.open_editor("A.java", "java", "😀 userName", &[selection]);
        run(&mut OiCamelCase::default(), &host, "to-snake");
        assert_eq!(host.editor_text(), "😀 userName");
        assert_eq!(host.editor_version(), 1);
    }
}

#[test]
fn direct_and_picker_accept_names_that_would_become_code_keywords() {
    let host = MockHost::install();
    let mut plugin = OiCamelCase::default();
    for cmd in ["to-camel", "pick"] {
        host.open_editor("Test.java", "java", "int CLASS = 0;", &[(0, 5, 0, 5)]);
        if cmd == "pick" {
            host.answer_next_prompt(Some(&["camel:split"]));
        }
        run(&mut plugin, &host, cmd);
        assert_eq!(host.editor_text(), "int class = 0;");
        assert_eq!(host.editor_version(), 2);
    }
}

#[test]
fn invalid_setting_arrays_discard_partial_values() {
    let host = MockHost::install();
    host.open_editor("Test.java", "java", "userName", &[(0, 2, 0, 2)]);
    host.set_setting("cycleStyles", r#"["snake_case"]oops"#);
    run(&mut OiCamelCase::default(), &host, "cycle");
    assert_eq!(host.editor_text(), "UserName");
}

#[test]
fn json_collision_cancels_every_command_before_writing() {
    for (cmd, answer, source) in [
        ("to-camel", None, "user_id"),
        ("cycle-backward", None, "UserId"),
        ("cycle", None, "user-id"),
        ("pick", Some("camel:split"), "user_id"),
    ] {
        let input = format!(r#"{{"{source}":1,"user\u0049d" /* existing */ :2}}"#);
        let host = MockHost::install();
        host.open_editor("obj.jsonc", "jsonc", &input, &[(0, 4, 0, 4)]);
        if let Some(key) = answer {
            host.answer_next_prompt(Some(&[key]));
        }
        run(&mut OiCamelCase::default(), &host, cmd);
        assert_eq!(host.editor_text(), input, "{cmd}");
        assert_eq!(host.editor_version(), 1, "{cmd}");
    }
}

#[test]
fn json_checks_the_complete_result_of_partial_and_multi_cursor_edits() {
    let host = MockHost::install();
    let input = r#"{"pre_user_id":1,"pre_userId":2,"field_name":3}"#;
    host.open_editor("foo.json", "json", input, &[(0, 6, 0, 13), (0, 35, 0, 35)]);
    run(&mut OiCamelCase::default(), &host, "to-camel");
    assert_eq!(host.editor_text(), input);
    assert_eq!(host.editor_version(), 1);

    let input = r#"{"user_id":1,"user-id":2}"#;
    host.open_editor("foo.json", "json", input, &[(0, 4, 0, 4), (0, 16, 0, 16)]);
    run(&mut OiCamelCase::default(), &host, "to-camel");
    assert_eq!(host.editor_text(), input);
    assert_eq!(host.editor_version(), 1);
}

#[test]
fn protected_spellings_are_restored_across_styles_without_overriding_lower_camel() {
    for (original, cmd, expected) in [
        ("get_mysql_oauth", "to-camel", "getMySQLOAuth"),
        ("mysql_client", "to-camel", "mysqlClient"),
        ("ios_app", "to-pascal", "iOSApp"),
        ("parse_graphql", "to-train", "Parse-GraphQL"),
        ("__MYSQL_CLIENT__", "to-pascal", "__MySQLClient__"),
        ("user_name", "to-pascal", "UserName"),
    ] {
        let host = MockHost::install();
        host.set_setting("protectedWords", r#"["MySQL","OAuth","iOS","GraphQL"]"#);
        host.open_editor("test.txt", "plaintext", original, &[(0, 2, 0, 2)]);
        run(&mut OiCamelCase::default(), &host, cmd);
        assert_eq!(host.editor_text(), expected, "{original}");
    }
}

/// 从宿主中重新读取编辑后的选区，检查 UTF-16 行列和原始光标顺序。
fn current_ranges(host: &MockHost) -> Vec<(u32, u32, u32, u32)> {
    host.invocation()
        .editor()
        .unwrap()
        .selections()
        .unwrap()
        .iter()
        .map(|r| (r.start.line, r.start.character, r.end.line, r.end.character))
        .collect()
}

#[test]
fn caret_tracks_letters_through_pick_preview_and_separator_changes() {
    let host = MockHost::install();
    host.open_editor("example.txt", "text", "user2Name", &[(0, 6, 0, 6)]);
    let mut plugin = OiCamelCase::default();
    run(&mut plugin, &host, "cycle");
    assert_eq!(current_ranges(&host), vec![(0, 6, 0, 6)]);
    host.answer_next_prompt(Some(&["snake:previous"]));
    run(&mut plugin, &host, "pick");
    assert_eq!(host.editor_text(), "user2_name");
    assert_eq!(current_ranges(&host), vec![(0, 7, 0, 7)]);
    run(&mut plugin, &host, "to-camel");
    assert_eq!(current_ranges(&host), vec![(0, 6, 0, 6)]);
}

#[test]
fn mixed_selections_preserve_utf16_offsets_across_multiple_edits() {
    let host = MockHost::install();
    host.open_editor(
        "example.txt",
        "text",
        "😀 userId teamName\r\notherName",
        &[(1, 9, 1, 9), (0, 13, 0, 13), (0, 3, 0, 9)],
    );
    run(&mut OiCamelCase::default(), &host, "to-snake");
    assert_eq!(host.editor_text(), "😀 user_id team_name\r\nother_name");
    assert_eq!(
        current_ranges(&host),
        vec![(1, 10, 1, 10), (0, 14, 0, 14), (0, 3, 0, 10)]
    );
}

#[test]
fn protected_spelling_with_digits_advances_to_next_distinct_style() {
    let host = MockHost::install();
    host.set_setting("protectedWords", r#"["MySQL"]"#);
    host.open_editor("Demo.java", "java", "getMysql2Connection", &[(0, 3, 0, 3)]);
    let mut plugin = OiCamelCase::default();
    run(&mut plugin, &host, "cycle");
    assert_eq!(host.editor_text(), "GetMySQL2Connection");
    run(&mut plugin, &host, "cycle-backward");
    assert_eq!(host.editor_text(), "getMySQL2Connection");
}

#[test]
fn several_carets_in_one_word_still_use_one_document_edit() {
    let host = MockHost::install();
    host.open_editor(
        "example.txt",
        "text",
        "😀 userName",
        &[(0, 7, 0, 7), (0, 9, 0, 9)],
    );
    let mut plugin = OiCamelCase::default();
    run(&mut plugin, &host, "to-screaming-snake");
    assert_eq!(host.editor_text(), "😀 USER_NAME");
    assert_eq!(current_ranges(&host), [(0, 8, 0, 8), (0, 10, 0, 10)]);
    assert_eq!(host.editor_version(), 2);
    run(&mut plugin, &host, "to-camel");
    assert_eq!(host.editor_text(), "😀 userName");
    assert_eq!(current_ranges(&host), [(0, 7, 0, 7), (0, 9, 0, 9)]);
    assert_eq!(host.editor_version(), 3);
}

#[test]
fn json_guard_rejects_escape_changes_and_partial_literals_atomically() {
    for (input, start, end) in [
        (r#"{"safe_key":"\nuser_name"}"#, 16, 16),
        (r#"{"safe_key":"\u0041UserName"}"#, 21, 21),
        (r#"{"safe_key":true}"#, 13, 16),
        (r#"{"safe_key":false}"#, 13, 16),
        (r#"{"safe_key":null}"#, 13, 16),
        (r#"{"safe_key":1e-3}"#, 13, 14),
    ] {
        for cmd in ["to-pascal", "cycle", "cycle-backward", "pick"] {
            let host = MockHost::install();
            host.open_editor("a.json", "json", input, &[(0, 3, 0, 3), (0, start, 0, end)]);
            if cmd == "pick" {
                host.answer_next_prompt(Some(&["pascal:split"]));
            }
            run(&mut OiCamelCase::default(), &host, cmd);
            assert_eq!(host.editor_text(), input, "{cmd}");
            assert_eq!(host.editor_version(), 1);
        }
    }
}
