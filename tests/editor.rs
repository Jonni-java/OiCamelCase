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
fn batch_converts_all_identifiers_inside_code_selection() {
    let host = MockHost::install();
    let sql = "SELECT user_name, create_time FROM sys_user;";
    host.open_editor(
        "/project/query.sql",
        "sql",
        sql,
        &[(0, 0, 0, sql.len() as u32)],
    );
    host.answer_next_prompt(Some(&["camel"]));
    let mut plugin = OiCamelCase::default();

    run(&mut plugin, &host, "convert-selection-identifiers");
    assert_eq!(
        host.editor_text(),
        "SELECT userName, createTime FROM sysUser;"
    );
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

/// 对完整文本执行一次批量转换，列号与 SDK 一样按 UTF-16 计算。
fn batch(language: &str, input: &str, target: &str) -> String {
    let host = MockHost::install();
    let line = input.matches('\n').count() as u32;
    let column = input.rsplit('\n').next().unwrap().encode_utf16().count() as u32;
    host.open_editor("fixture", language, input, &[(0, 0, line, column)]);
    host.answer_next_prompt(Some(&[target]));
    run(
        &mut OiCamelCase::default(),
        &host,
        "convert-selection-identifiers",
    );
    host.editor_text()
}

#[test]
fn json_batch_only_changes_keys_and_preserves_values_escapes_and_comments() {
    let json = r#"{"is_active":true,"name":"USER_ID","missing":null,"row_list":[{"has_id":false,"rate":1e-3}]}"#;
    assert_eq!(
        batch("json", json, "pascal"),
        r#"{"IsActive":true,"Name":"USER_ID","Missing":null,"RowList":[{"HasId":false,"Rate":1e-3}]}"#
    );
    let jsonc = r#"{"user_id" : "x\"y: data_id", /* "fake_key": */ "team\u0049d":"raw_value"}"#;
    assert_eq!(
        batch("jsonc", jsonc, "camel"),
        r#"{"userId" : "x\"y: data_id", /* "fake_key": */ "team\u0049d":"raw_value"}"#
    );
}

#[test]
fn batch_does_not_create_duplicate_json_keys() {
    let conflict = r#"{"user_id":1, "userId":2}"#;
    assert_eq!(batch("json", conflict, "camel"), conflict);
    let escaped_conflict =
        r#"{"user_id" : "x\"y: data_id", /* "fake_key": */ "user\u0049d":"raw_value"}"#;
    assert_eq!(batch("jsonc", escaped_conflict, "camel"), escaped_conflict);
    assert_eq!(
        batch("json", r#"[{"user_id":1},{"userId":2}]"#, "camel"),
        r#"[{"userId":1},{"userId":2}]"#
    );
}

#[test]
fn sql_batch_preserves_literals_keywords_comment_markers_and_quoted_identifiers() {
    let sql = "SELECT user_id, \"Quoted_Column\" FROM sys_user WHERE status='IN_PROGRESS' AND x='a''b_c'; --testCase\n/* keep_me */ SELECT retry_id, $$a_b$$;";
    assert_eq!(
        batch("sql", sql, "camel"),
        "SELECT userId, \"Quoted_Column\" FROM sysUser WHERE status='IN_PROGRESS' AND x='a''b_c'; --testCase\n/* keep_me */ SELECT retryId, $$a_b$$;"
    );
}

#[test]
fn code_batch_preserves_operators_keywords_numbers_strings_and_mixed_identifiers() {
    let java = "int delta = -userCount; i--; n=0xFF; totalSum=fooBar-offset; // doNotChange\r\n\
                double sampleRate = 1e-3 + 0x1.fp+3; /* keepMe */ 用户Name = \"aValue\";";
    assert_eq!(
        batch("java", java, "snake"),
        "int delta = -user_count; i--; n=0xFF; total_sum=foo_bar-offset; // doNotChange\r\n\
         double sample_rate = 1e-3 + 0x1.fp+3; /* keepMe */ 用户Name = \"aValue\";"
    );
    assert_eq!(
        batch(
            "typescript",
            "const user_id = true; let is_valid = false; // a_comment",
            "pascal"
        ),
        "const UserId = true; let IsValid = false; // a_comment"
    );
    assert_eq!(
        batch(
            "python",
            "if is_ready:\n    print_value = f'keep_me' # skip_me\n    return None",
            "camel"
        ),
        "if isReady:\n    printValue = f'keep_me' # skip_me\n    return None"
    );
}

#[test]
fn batch_respects_partial_selection_boundaries_and_context_before_selection() {
    let host = MockHost::install();
    let input = "/* before\nhidden_id */ user_id and_more\n\"private_value\"";
    host.open_editor("A.java", "java", input, &[(1, 0, 1, 26), (2, 1, 2, 14)]);
    host.answer_next_prompt(Some(&["camel"]));
    run(
        &mut OiCamelCase::default(),
        &host,
        "convert-selection-identifiers",
    );
    assert_eq!(
        host.editor_text(),
        "/* before\nhidden_id */ userId and_more\n\"private_value\""
    );
}

#[test]
fn batch_rejects_invalid_code_names_and_keyword_outputs() {
    let input = "int userId = 2;";
    for target in ["dot", "kebab", "train", "title", "space"] {
        assert_eq!(batch("java", input, target), input);
    }
    assert_eq!(batch("java", "int CLASS = 1;", "camel"), "int CLASS = 1;");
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
fn batch_overlaps_are_merged_before_conversion_and_notification() {
    let host = MockHost::install();
    host.set_setting("notifyOnSkip", "true");
    host.open_editor(
        "Test.java",
        "java",
        "userId createdAt",
        &[(0, 0, 0, 6), (0, 0, 0, 16), (0, 1, 0, 11)],
    );
    host.answer_next_prompt(Some(&["snake"]));
    run(
        &mut OiCamelCase::default(),
        &host,
        "convert-selection-identifiers",
    );
    assert_eq!(host.editor_text(), "user_id created_at");
    assert_eq!(host.editor_version(), 2);
    assert_eq!(host.notifications().len(), 1);
    assert!(host.notifications()[0].body.contains(" 2 "));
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
fn jsonc_collisions_include_keys_outside_selection_and_comments_before_colon() {
    let host = MockHost::install();
    let text = r#"{"user_id":1, "userId" /* original */ :2}"#;
    host.open_editor("data.jsonc", "jsonc", text, &[(0, 2, 0, 9)]);
    host.answer_next_prompt(Some(&["camel"]));
    run(
        &mut OiCamelCase::default(),
        &host,
        "convert-selection-identifiers",
    );
    assert_eq!(host.editor_text(), text);
    assert_eq!(host.editor_version(), 1);
}

#[test]
fn code_batch_respects_language_specific_literals_and_comments() {
    for (language, input, expected) in [
        (
            "rust",
            "let user_id: u32 = 2; let label = br#\"keep_me\"#; /* outer /* nested */ keep_me */",
            "let UserId: U32 = 2; let Label = br#\"keep_me\"#; /* outer /* nested */ keep_me */",
        ),
        (
            "python",
            "message_id = '''raw_value\n# raw_comment'''  # do_not_change\nuser_id = 2",
            "messageId = '''raw_value\n# raw_comment'''  # do_not_change\nuserId = 2",
        ),
        (
            "java",
            "String label_value = \"\"\"\ntext_value\n\"\"\"; int old_id;",
            "string labelValue = \"\"\"\ntext_value\n\"\"\"; int oldId;",
        ),
        (
            "javascript",
            "const field_id = /keep_me[a-z]/g; const other_id = 'skip_me';",
            "const fieldId = /keep_me[a-z]/g; const otherId = 'skip_me';",
        ),
        (
            "typescript",
            "const field_id = a / b; /* before\n hidden_id */ const other_id = 3;",
            "const fieldId = a / b; /* before\n hidden_id */ const otherId = 3;",
        ),
        (
            "sql",
            "SELECT field_id, $tag$raw_value$tag$, 'foo''bar_value', [my_field] FROM my_table;",
            "SELECT fieldId, $tag$raw_value$tag$, 'foo''bar_value', [my_field] FROM myTable;",
        ),
    ] {
        let target = if language == "rust" {
            "pascal"
        } else {
            "camel"
        };
        assert_eq!(batch(language, input, target), expected, "{language}");
    }
}

#[test]
fn malformed_and_unsupported_batch_inputs_fail_closed() {
    let input = "raw_value = 'a_b' # not_a_variable";
    assert_eq!(batch("unknown", input, "camel"), input);
    let malformed = r#"{"user_id":1,"broken":"unfinished_key"#;
    assert_eq!(batch("json", malformed, "camel"), malformed);
    assert_eq!(
        batch("java", "/* never_closed\nother_name", "camel"),
        "/* never_closed\nother_name"
    );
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
fn batch_selection_can_be_disjoint_and_contain_surrogate_pairs_and_crlf() {
    let host = MockHost::install();
    let input = "😀 userId keepThis\r\n  otherId 用户Name";
    host.open_editor("A.java", "java", input, &[(1, 2, 1, 14), (0, 3, 0, 9)]);
    host.answer_next_prompt(Some(&["snake"]));
    run(
        &mut OiCamelCase::default(),
        &host,
        "convert-selection-identifiers",
    );
    assert_eq!(
        host.editor_text(),
        "😀 user_id keepThis\r\n  other_id 用户Name"
    );
    assert_eq!(host.editor_version(), 2);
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
fn large_batch_preserves_every_literal_and_commits_once() {
    let input = "int userId = -itemCount; // keepMe\r\n".repeat(10_000);
    let expected = "int user_id = -item_count; // keepMe\r\n".repeat(10_000);
    let host = MockHost::install();
    host.open_editor("A.java", "java", &input, &[(0, 0, 10_000, 0)]);
    host.answer_next_prompt(Some(&["snake"]));
    run(
        &mut OiCamelCase::default(),
        &host,
        "convert-selection-identifiers",
    );
    assert_eq!(host.editor_text(), expected);
    assert_eq!(host.editor_version(), 2);
}

#[test]
fn batch_protects_nested_script_templates_and_converts_sql_parameters() {
    let script =
        "const user_id = `outer_name ${format(`inner_name`)} last_name`; const retry_id = 1;";
    let expected =
        "const userId = `outer_name ${format(`inner_name`)} last_name`; const retryId = 1;";
    assert_eq!(batch("javascript", script, "camel"), expected);
    assert_eq!(
        batch(
            "sql",
            "SELECT user_id FROM sys_user WHERE user_id = :user_id AND parent_id = @parent_id;",
            "camel"
        ),
        "SELECT userId FROM sysUser WHERE userId = :userId AND parentId = @parentId;"
    );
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
fn json_only_blocks_new_collisions_in_the_same_object() {
    let input = r#"[{"user_id":"user_id","order_no":1},{"userId":2,"nested":{"user_id":3}},{"old":0,"old":1}]"#;
    let expected = r#"[{"userId":"user_id","orderNo":1},{"userId":2,"nested":{"userId":3}},{"old":0,"old":1}]"#;
    assert_eq!(batch("json", input, "camel"), expected);
    let host = MockHost::install();
    host.open_editor("test.json", "json", input, &[(0, 4, 0, 4)]);
    run(&mut OiCamelCase::default(), &host, "to-camel");
    assert_eq!(host.editor_text(), input.replacen("user_id", "userId", 1));
}

#[test]
fn plain_field_lists_can_repeat_names() {
    assert_eq!(
        batch("plaintext", "user_id, order_no\nuser_id team_name", "camel"),
        "userId, orderNo\nuserId teamName"
    );
}

#[test]
fn batch_converts_selected_names_independently_of_matching_spellings() {
    for input in [
        "const orderId = 7; const order_id = 9; const sumValue = orderId + order_id;",
        "const order_id = 9; const orderId = 7;",
        "const orderId = 7; const OrderId = 8;",
    ] {
        let expected = input
            .replace("orderId", "order_id")
            .replace("OrderId", "order_id")
            .replace("sumValue", "sum_value");
        assert_eq!(batch("javascript", input, "snake"), expected);
    }
    let host = MockHost::install();
    let input = "const itemId = 7;\nconst item_id = 9;";
    host.open_editor("data.ts", "typescript", input, &[(0, 0, 0, 17)]);
    host.answer_next_prompt(Some(&["snake"]));
    run(
        &mut OiCamelCase::default(),
        &host,
        "convert-selection-identifiers",
    );
    assert_eq!(host.editor_text(), "const item_id = 7;\nconst item_id = 9;");
    assert_eq!(host.editor_version(), 2);
}

#[test]
fn batch_does_not_infer_bindings_in_unselected_functions() {
    let first = "function a(){let user_id=1;let order_no=2;}";
    for second in [
        "function b(){let user_id=3;}",
        "function b(){let userId=3;}",
        "function b(){return {user_id: 3};}",
        "function b(){let unfinished = '",
    ] {
        let input = format!("{first}\n{second}");
        let expected = format!("function a(){{let userId=1;let orderNo=2;}}\n{second}");
        assert_partial_batch("javascript", &input, first, "camel", &expected);
    }
}

#[test]
fn batch_keeps_interpolated_strings_without_blocking_names_outside_them() {
    for (language, input) in [
        (
            "typescript",
            "const userId = 7; const textValue = `id=${userId}`;",
        ),
        (
            "javascript",
            "const userId = 7; const textValue = `outer ${`id=${userId}`}`;",
        ),
        (
            "python",
            r#"userId = 7
textValue = f"id={userId}""#,
        ),
        ("python", "userId = 7\ntextValue = rf'{userId!r}'"),
        (
            "kotlin",
            r#"val userId = 7
val textValue = "id=$userId""#,
        ),
        (
            "scala",
            r#"val userId = 7
val textValue = s"id=${userId}""#,
        ),
        (
            "rust",
            r#"fn main() { let userId = 7; println!("{userId}"); }"#,
        ),
    ] {
        let expected = input
            .replacen("userId", "user_id", 1)
            .replace("textValue", "text_value");
        assert_eq!(batch(language, input, "snake"), expected, "{language}");
    }
    assert_eq!(
        batch("javascript", "const otherName = `value=${count}`;", "snake"),
        "const other_name = `value=${count}`;"
    );
}

#[test]
fn batch_converts_members_calls_types_and_constants_but_keeps_operators() {
    let input = "class Demo { String formatName(String userName) { return userName.trim().toUpperCase(); } }";
    let expected = "class demo { string format_name(string user_name) { return user_name.trim().to_upper_case(); } }";
    assert_eq!(batch("java", input, "snake"), expected);
    assert_eq!(
        batch("java", "final int MAX_RETRY = row.retry_count;", "camel"),
        "final int maxRetry = row.retryCount;"
    );
    assert_eq!(
        batch(
            "typescript",
            "const totalSum = myData?.readValue() + myData.itemPrice;",
            "snake"
        ),
        "const total_sum = my_data?.read_value() + my_data.item_price;"
    );
    assert_eq!(
        batch("rust", "let currentValue = MyApi::readValue();", "snake"),
        "let current_value = my_api::read_value();"
    );
}

#[test]
fn batch_leaves_interpolated_references_beyond_selection_untouched() {
    let host = MockHost::install();
    let input = "const userId = 7;\nconst label = `id=${userId}`;";
    host.open_editor("sample.ts", "typescript", input, &[(0, 0, 0, 17)]);
    host.answer_next_prompt(Some(&["snake"]));
    run(
        &mut OiCamelCase::default(),
        &host,
        "convert-selection-identifiers",
    );
    assert_eq!(host.editor_text(), input.replacen("userId", "user_id", 1));
    assert_eq!(host.editor_version(), 2);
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

#[test]
fn json_guard_allows_safe_explicit_words_but_batch_only_changes_keys() {
    let input = r#"{"safe_key":"\nuser_name\u0041","description":"other_name"}"#;
    let host = MockHost::install();
    host.open_editor("a.jsonc", "jsonc", input, &[(0, 15, 0, 24), (0, 48, 0, 48)]);
    run(&mut OiCamelCase::default(), &host, "to-camel");
    assert_eq!(
        host.editor_text(),
        r#"{"safe_key":"\nuserName\u0041","description":"otherName"}"#
    );
    assert_eq!(
        batch("json", input, "camel"),
        input.replace("safe_key", "safeKey")
    );
}

#[test]
fn sql_guard_respects_dialect_and_cancels_ambiguous_quotes() {
    let input = r"SELECT user_id, '\', 'keep_this' FROM my_table;";
    assert_eq!(batch("sql", input, "camel"), input);
    for dialect in ["sqlite", "postgresql"] {
        assert_eq!(
            batch(dialect, input, "camel"),
            r"SELECT userId, '\', 'keep_this' FROM myTable;"
        );
    }
    let postgres = r"SELECT user_id, E'it\'s keep_this', 'more_data';";
    assert_eq!(
        batch("postgresql", postgres, "camel"),
        postgres.replace("user_id", "userId")
    );
    let mysql = r"SELECT user_id, 'it\'s keep_this', 'more_data';";
    assert_eq!(batch("mysql", mysql, "camel"), mysql);
    let broken = "SELECT user_id, 'keep_this";
    assert_eq!(batch("sql", broken, "camel"), broken);
}

#[test]
fn scanner_script_division_and_regular_expressions() {
    for input in [
        "const itemCount = 4;\nconst totalValue = (8 + 4) / itemCount;\nconsole.log(totalValue);",
        "const itemCount = 4; const totalValue = fn(12) /* size */ / itemCount / 2;",
        "const itemCount = 4; if (ok && fn(0)) /keepThis[\\/]/g.test(word); use(itemCount);",
        "const itemCount = 4; const totalValue = obj.of / itemCount; const rx = /keepThis/;",
    ] {
        let expected = input
            .replace("itemCount", "item_count")
            .replace("totalValue", "total_value");
        for language in ["javascript", "typescript"] {
            assert_eq!(batch(language, input, "snake"), expected);
        }
    }
}

#[test]
fn scanner_rust_distinguishes_lifetime_label_and_char() {
    for input in [
        r#"fn main() { let userName: &'static str = "a"; println!("{}", userName); }"#,
        "fn test<'myLife>(userName: &'myLife str) -> &'myLife str { userName }",
        r"fn main(){ let userName = 'a'; 'someLabel: loop { if userName != '\n' { break 'someLabel; } } }",
        r##"let userName = b'x'; let rawValue = r#"keepThis"#; consume(userName, rawValue);"##,
    ] {
        let expected = input
            .replace("userName", "user_name")
            .replace("rawValue", "raw_value");
        assert_eq!(batch("rust", input, "snake"), expected);
    }
    assert_eq!(
        batch("rust", "let r#user_id = 12; read_id(r#user_id);", "pascal"),
        "let r#UserId = 12; ReadId(r#UserId);"
    );
}

#[test]
fn scanner_converts_jvm_type_references_and_preserves_nested_comments() {
    for (language, input, expected) in [
        (
            "java",
            "import java.util.*;\nclass Demo { List<String> userNames = new ArrayList<>(); }",
            "import java.util.*;\nclass demo { list<string> user_names = new array_list<>(); }",
        ),
        (
            "java",
            "class Demo { Map<MyKey, List<UserDTO[]>> userNames; TeamInfo read(UserDTO x) { return null; } }",
            "class demo { map<my_key, list<user_dto[]>> user_names; team_info read(user_dto x) { return null; } }",
        ),
        (
            "kotlin",
            "fun main() { /* outer /* inner */ myLabel */ val userNames: Int = 42; println(userNames) }",
            "fun main() { /* outer /* inner */ myLabel */ val user_names: int = 42; println(user_names) }",
        ),
        (
            "scala",
            "/* outer /* nested */ myLabel */ val userNames: Seq[MyType] = Seq.empty",
            "/* outer /* nested */ myLabel */ val user_names: seq[my_type] = seq.empty",
        ),
    ] {
        assert_eq!(batch(language, input, "snake"), expected, "{language}");
    }
}

#[test]
fn scanner_aborts_instead_of_losing_references_after_unterminated_tokens() {
    for (lang, input) in [
        (
            "javascript",
            "const userName = 1; const rx = /name\nuse(userName)",
        ),
        ("javascript", "const userName = 1; const msg = `hello"),
        ("rust", "let userName = 1; /* broken /* inner */"),
        ("java", "int userName = 1; String x = \"unterminated"),
    ] {
        assert_eq!(batch(lang, input, "snake"), input);
    }
}

#[test]
fn batch_converts_script_fields_destructuring_and_shorthand_except_strings() {
    for (input, expected) in [
        (
            r#"const row = {userId: 42}; console.log(row["userId"]);"#,
            r#"const row = {user_id: 42}; console.log(row["userId"]);"#,
        ),
        (
            r#"const {userId} = JSON.parse('{"userId":42}'); console.log(userId);"#,
            r#"const {user_id} = json.parse('{"userId":42}'); console.log(user_id);"#,
        ),
        (
            "const userId = 42; console.log(JSON.stringify({userId}));",
            "const user_id = 42; console.log(json.stringify({user_id}));",
        ),
        (
            "const userId = 42; send({id: 1, /* keep */ userId /* external */, name: 'x'});",
            "const user_id = 42; send({id: 1, /* keep */ user_id /* external */, name: 'x'});",
        ),
        (
            "const {nestedRow: {userId = 1}} = data; consume(userId);",
            "const {nested_row: {user_id = 1}} = data; consume(user_id);",
        ),
        (
            "const {userId: localName} = row; use(localName);",
            "const {user_id: local_name} = row; use(local_name);",
        ),
        (
            "const userId = 42; const add = (x) => ({ userId, x });",
            "const user_id = 42; const add = (x) => ({ user_id, x });",
        ),
        (
            "class Row { userId = 42; } use(new Row()['userId']);",
            "class row { user_id = 42; } use(new row()['userId']);",
        ),
        (
            "const row = {userId: 42}; console.log(row.userId);",
            "const row = {user_id: 42}; console.log(row.user_id);",
        ),
    ] {
        for language in ["javascript", "typescript"] {
            let code = format!("{input}\nconst orderCount = 1; consume(orderCount);");
            let output = format!("{expected}\nconst order_count = 1; consume(order_count);");
            assert_eq!(batch(language, &code, "snake"), output, "{input}");
        }
    }
}

#[test]
fn batch_converts_python_parameters_and_keyword_arguments_except_strings() {
    for input in [
        "def showId(**kwargs):\n    print(kwargs['userId'])\nshowId(userId=42)",
        "def showId(userId):\n    print(userId)\nshowId( userId = 42 )",
        "send(1, # keep\n    userId = 42)",
    ] {
        let code = format!("{input}\norderCount = 1\nprint(orderCount)");
        let expected = code
            .replace("orderCount", "order_count")
            .replace("showId", "show_id")
            .replace("userId", "user_id")
            .replace("'user_id'", "'userId'");
        assert_eq!(batch("python", &code, "snake"), expected);
    }
}

#[test]
fn batch_allows_same_spelling_for_different_roles() {
    let script = "const userId = 42; const label = ok ? userId : 0; log(1, userId, 2);";
    assert_eq!(
        batch("javascript", script, "snake"),
        script.replace("userId", "user_id")
    );
    let python = "userId = 42\nprint(userId == 42)";
    assert_eq!(
        batch("python", python, "snake"),
        python.replace("userId", "user_id")
    );
    for (language, input) in [
        ("python", "userId = 1\nsend(user_id=2)"),
        ("typescript", "const userId = 1; send({user_id: 2});"),
    ] {
        assert_eq!(
            batch(language, input, "snake"),
            input.replace("userId", "user_id")
        );
    }
}

/// 只选中首行的首个 ASCII 片段，核对完整文档并确保一次转换最多提交一次。
fn assert_partial_batch(language: &str, input: &str, name: &str, target: &str, expected: &str) {
    let host = MockHost::install();
    let start = input.find(name).unwrap() as u32;
    let end = start + name.len() as u32;
    host.open_editor("fixture", language, input, &[(0, start, 0, end)]);
    host.answer_next_prompt(Some(&[target]));
    run(
        &mut OiCamelCase::default(),
        &host,
        "convert-selection-identifiers",
    );
    assert_eq!(host.editor_text(), expected, "{language} {input}");
    assert_eq!(host.editor_version(), if input == expected { 1 } else { 2 });
}

#[test]
fn sql_collision_checks_include_unselected_columns_and_quoted_names() {
    for input in [
        "INSERT INTO people (user_id, userId) VALUES (17, 42);",
        "UPDATE people SET userId = 42, user_id = 17;",
        "SELECT user_id, userId FROM people;",
        "SELECT a.user_id, a.userId FROM people a;",
        "INSERT INTO people (user_id, \"userid\") VALUES (17, 42);",
    ] {
        for dialect in ["sql", "sqlite", "postgresql", "mysql"] {
            assert_eq!(batch(dialect, input, "camel"), input, "{dialect} {input}");
            assert_partial_batch(dialect, input, "user_id", "camel", input);
        }
    }
    for input in [
        "SELECT user_id, [UserId] FROM people;",
        "SELECT user_id, USERID FROM people;",
        "SELECT user_id, `UserID` FROM people;",
    ] {
        assert_eq!(batch("sqlite", input, "pascal"), input);
    }
}

#[test]
fn sql_single_quoted_write_columns_cannot_merge() {
    for input in [
        "INSERT INTO people (user_id, 'userId') VALUES (17, 42);",
        "INSERT OR IGNORE INTO main.people /* columns */ ('USERID', user_id) VALUES (42, 17);",
        "REPLACE INTO people (user_id, /* next */ 'userId') VALUES (17, 42);",
        "UPDATE people SET user_id = 17, 'userId' = 42;",
        "UPDATE people SET 'userId' = 42, user_id = 17;",
        "UPDATE people SET (user_id, 'userId') = (17, 42);",
        "SELECT other_name FROM team; INSERT INTO people (user_id, 'userId') VALUES (17, 42);",
    ] {
        for dialect in ["sql", "sqlite"] {
            assert_eq!(batch(dialect, input, "camel"), input, "{dialect} {input}");
            assert_partial_batch(dialect, input, "user_id", "camel", input);
        }
    }
}

#[test]
fn sql_values_and_predicates_are_not_write_columns() {
    for input in [
        "SELECT 'userId', user_id, 'userId' AS label_name FROM people;",
        "INSERT INTO people (user_id, other_name) VALUES (17, 'userId');",
        "INSERT INTO people SELECT user_id, printf('%s', 'userId') FROM users;",
        "UPDATE people SET user_id = 'userId', note = printf('%s', 'userId');",
        "UPDATE people SET user_id = 1 WHERE 'userId' = other_name;",
        "UPDATE people SET user_id = 1; SELECT 'userId', user_id FROM people;",
    ] {
        for dialect in ["sql", "sqlite", "postgresql"] {
            let expected = input
                .replace("user_id", "userId")
                .replace("other_name", "otherName")
                .replace("label_name", "labelName");
            assert_eq!(
                batch(dialect, input, "camel"),
                expected,
                "{dialect} {input}"
            );
        }
    }
}

#[test]
fn sql_aliases_cannot_shadow_columns_or_ordering() {
    for input in [
        "SELECT score AS user_id, userId FROM people ORDER BY userId;",
        "SELECT userId, score AS user_id FROM people ORDER BY user_id;",
        "SELECT score AS user_id FROM people ORDER BY userId;",
        "SELECT score AS user_id, p.userId FROM people p;",
        "SELECT p.userId, score AS user_id FROM people p;",
        "SELECT score AS userId, user_id FROM people ORDER BY userId;",
        "SELECT 1 AS user_id, 2 AS \"userId\";",
        "SELECT score AS user_id, userId AS other_name FROM people ORDER BY userId;",
    ] {
        for dialect in ["sql", "sqlite", "mysql", "postgresql"] {
            assert_eq!(batch(dialect, input, "camel"), input, "{dialect} {input}");
            assert_partial_batch(dialect, input, "user_id", "camel", input);
        }
    }
    for dialect in ["sql", "sqlite"] {
        let input = "SELECT score AS user_id, 2 AS 'userId' FROM people;";
        assert_eq!(batch(dialect, input, "camel"), input);
    }
}

#[test]
fn sql_converts_selected_alias_or_reference_without_changing_the_other() {
    for input in [
        "SELECT score AS user_id FROM people ORDER BY user_id;",
        "SELECT score AS user_id FROM people ORDER BY \"USER_ID\";",
        "SELECT score AS \"USER_ID\" FROM people ORDER BY user_id;",
        "SELECT score user_id FROM people ORDER BY user_id;",
    ] {
        for dialect in ["sql", "sqlite"] {
            let expected = input.replacen("user_id", "userId", 1);
            assert_partial_batch(dialect, input, "user_id", "camel", &expected);
        }
    }
}

#[test]
fn sql_nonconflicting_aliases_still_convert() {
    for input in [
        "SELECT user_id AS userId FROM people;",
        "SELECT p.user_id AS userId FROM people p;",
        "SELECT score AS user_id FROM people ORDER BY user_id;",
        "SELECT score AS user_id FROM people; SELECT userId FROM people;",
        "SELECT 1 AS user_id; SELECT user_id FROM people;",
    ] {
        assert_eq!(
            batch("sql", input, "camel"),
            input.replace("user_id", "userId")
        );
    }
}

#[test]
fn sql_guard_allows_repeat_references_qualified_columns_and_separate_statements() {
    for input in [
        "SELECT user_id, user_id FROM people WHERE user_id = :user_id;",
        "SELECT a.user_id, b.userId FROM people a JOIN people b ON a.id = b.id;",
        "SELECT user_id AS userId FROM people;",
        "SELECT user_id FROM people; SELECT userId FROM people;",
        "INSERT INTO people(user_id, order_id) VALUES (17, 42);",
        "UPDATE people SET user_id = 17 WHERE user_id = 42;",
    ] {
        let expected = input
            .replace("user_id", "userId")
            .replace("order_id", "orderId");
        assert_eq!(batch("sql", input, "camel"), expected);
    }
    assert_eq!(
        batch("text", "user_id, userId, user_id", "camel"),
        "userId, userId, userId"
    );
}

#[test]
fn sql_converts_function_names_but_preserves_comments_and_literals() {
    let input = r#"SELECT json_extract('{"user_id":42}', '$.user_id') AS user_id, group_concat /*collect*/ (order_id, ',') AS all_names, util.custom_function
    (order_id) FROM people;"#;
    let expected = input
        .replace("json_extract", "jsonExtract")
        .replace("group_concat", "groupConcat")
        .replace("custom_function", "customFunction")
        .replace("AS user_id", "AS userId")
        .replace("order_id", "orderId")
        .replace("all_names", "allNames");
    for dialect in ["sql", "sqlite", "postgresql", "mysql"] {
        assert_eq!(batch(dialect, input, "camel"), expected);
    }
    assert_eq!(
        batch("sql", "INSERT INTO user_list(user_id) VALUES (1);", "camel"),
        "INSERT INTO userList(userId) VALUES (1);"
    );
}

#[test]
fn sql_templates_allow_parameter_conversion_without_hiding_later_columns() {
    let input =
        "UPDATE people SET first_name=#{first_name}, last_name=#{last_name} WHERE id=${user_id};";
    let expected =
        "UPDATE people SET firstName=#{firstName}, lastName=#{lastName} WHERE id=${userId};";
    for language in ["sql", "mysql", "sqlite", "postgresql"] {
        assert_eq!(batch(language, input, "camel"), expected, "{language}");
        let typed = "SELECT userName FROM people WHERE id=#{userId,jdbcType=VARCHAR};";
        assert_eq!(
            batch(language, typed, "snake"),
            "SELECT user_name FROM people WHERE id=#{user_id,jdbcType=VARCHAR};"
        );
        let column = "UPDATE people SET user_id=#{userId} WHERE id=:userId;";
        assert_eq!(
            batch(language, column, "camel"),
            "UPDATE people SET userId=#{userId} WHERE id=:userId;"
        );
        let conflict = "UPDATE people SET user_id=#{first}, userId=#{second} WHERE id=#{id};";
        assert_eq!(batch(language, conflict, "camel"), conflict);
        assert_partial_batch(language, conflict, "user_id", "camel", conflict);
    }
    let input = "SELECT #{user_id}, 'keep_me', note_id FROM team_list; # keep_this";
    assert_partial_batch(
        "sql",
        input,
        "user_id",
        "camel",
        "SELECT #{userId}, 'keep_me', note_id FROM team_list; # keep_this",
    );
    assert_eq!(
        batch("mysql", input, "camel"),
        "SELECT #{userId}, 'keep_me', noteId FROM teamList; # keep_this"
    );
}

#[test]
fn sql_parameter_paths_keep_wrappers_options_and_quoted_keys() {
    let input = "SET user_id = #{row_data.user_id}, order_no = ${order_no}, city_id = #{row_map['city_id']};";
    let expected =
        "SET userId = #{rowData.userId}, orderNo = ${orderNo}, cityId = #{rowMap['city_id']};";
    assert_eq!(batch("sql", input, "camel"), expected);
    assert_eq!(
        batch("sqlite", "SELECT $user_name, :item_id, @order_id;", "camel"),
        "SELECT $userName, :itemId, @orderId;"
    );
    for input in [
        "UPDATE t SET user_id = #{first_name",
        "SELECT order_id FROM t WHERE id = ${row_id;",
        "SELECT order_id FROM t WHERE id = #{map['row_id]};",
    ] {
        assert_eq!(batch("sql", input, "camel"), input);
    }
}

#[test]
fn sql_array_brackets_never_expose_string_contents() {
    let input = "SELECT ARRAY['a]keep_this[', 'order_no'] AS new_names;";
    assert_eq!(
        batch("postgresql", input, "camel"),
        input.replace("new_names", "newNames")
    );
    assert_eq!(batch("sql", input, "camel"), input);
    let nested = "SELECT ARRAY[ARRAY['[INFO]order_no[0]']], list_items[1] AS item_name;";
    assert_eq!(
        batch("postgresql", nested, "camel"),
        nested
            .replace("list_items", "listItems")
            .replace("item_name", "itemName")
    );
    assert_eq!(
        batch("sqlite", "SELECT [keep_me], field_id FROM t;", "camel"),
        "SELECT [keep_me], fieldId FROM t;"
    );
}

#[test]
fn number_scanner_stops_before_ranges_and_hex_arithmetic() {
    for (language, input) in [
        ("rust", "let itemCount = 3; let indices = 0..itemCount;"),
        ("rust", "let itemCount = 3; let indices = 0..=itemCount;"),
        (
            "kotlin",
            "val itemCount = 3; for (i in 1..itemCount) println(i)",
        ),
        ("java", "int itemCount=1; System.out.print(0xFE+itemCount);"),
        ("java", "int itemCount=1; double z = 0x1.fp+3-itemCount;"),
        ("python", "itemCount=2\nprint(0xbe-itemCount)"),
        (
            "javascript",
            "const itemCount=2;console.log(0xFE+itemCount);",
        ),
        (
            "typescript",
            "const itemCount=2;use(1e+2+itemCount,1e-3,0xFe-itemCount);",
        ),
    ] {
        let expected = input
            .replace("itemCount", "item_count")
            .replace("System", "system");
        assert_eq!(batch(language, input, "snake"), expected, "{input}");
        let selected = input.replacen("itemCount", "item_count", 1);
        assert_partial_batch(language, input, "itemCount", "snake", &selected);
    }
}

#[test]
fn line_comments_stop_at_each_language_line_terminator() {
    for end in ["\r", "\r\n", "\n", "\u{2028}", "\u{2029}"] {
        let input = format!("const userId = 42; // keepThis{end}console.log(userId);");
        assert_eq!(
            batch("javascript", &input, "snake"),
            input.replace("userId", "user_id")
        );
        let selected = input.replacen("userId", "user_id", 1);
        assert_partial_batch("javascript", &input, "userId", "snake", &selected);
    }
    let input = "{\"user_id\":1, // note\r\"userId\":2, \"other_key\":3}";
    assert_eq!(batch("jsonc", input, "camel"), input);
}

#[test]
fn batch_converts_commented_members_calls_and_module_bindings() {
    for (input, expected) in [
        (
            r#"const row = JSON.parse('{"userId":42}'); console.log(row. /* external */ userId);"#,
            r#"const row = json.parse('{"userId":42}'); console.log(row. /* external */ user_id);"#,
        ),
        (
            r#"const row = JSON.parse('{"userId":42}'); console.log(row?. /* opt */ userId);"#,
            r#"const row = json.parse('{"userId":42}'); console.log(row?. /* opt */ user_id);"#,
        ),
        ("consumeId /* call */ (42);", "consume_id /* call */ (42);"),
        (
            "import { readFile as readText } from 'node:fs/promises'; console.log(typeof readText);",
            "import { read_file as read_text } from 'node:fs/promises'; console.log(typeof read_text);",
        ),
        (
            "import { default as fileTools, readFile as readText } from 'node:fs/promises'; use(readText);",
            "import { default as file_tools, read_file as read_text } from 'node:fs/promises'; use(read_text);",
        ),
        (
            "export { default as readText, readFile as loadFile } from 'node:fs/promises';",
            "export { default as read_text, read_file as load_file } from 'node:fs/promises';",
        ),
        (
            "import { userId, givenName as localName } from './row'; consume(userId, localName);",
            "import { user_id, given_name as local_name } from './row'; consume(user_id, local_name);",
        ),
        (
            "import * as fsTools from 'node:fs'; use(fsTools.readFile);",
            "import * as fs_tools from 'node:fs'; use(fs_tools.read_file);",
        ),
        (
            "export { readFile as readText } from 'node:fs/promises';",
            "export { read_file as read_text } from 'node:fs/promises';",
        ),
        (
            "export const userId = 1, itemCount = 2;",
            "export const user_id = 1, item_count = 2;",
        ),
        (
            "const row: Record<string, number> = getRow(); consume(row. /* attr */ userId);",
            "const row: record<string, number> = get_row(); consume(row. /* attr */ user_id);",
        ),
    ] {
        for language in ["typescript", "javascript"] {
            let code = format!("{input} const orderCount = 2; consume(orderCount);");
            let output = format!("{expected} const order_count = 2; consume(order_count);");
            assert_eq!(batch(language, &code, "snake"), output, "{input}");
        }
    }
}

#[test]
fn batch_converts_builtins_and_packages_but_keeps_language_modifiers() {
    for (language, input, target, expected) in [
        (
            "javascript",
            "const user_id = 42; console.log(user_id, process.pid);",
            "pascal",
            "const UserId = 42; Console.Log(UserId, Process.Pid);",
        ),
        (
            "typescript",
            "const userId = 42; console.log(globalThis.Number(userId));",
            "snake",
            "const user_id = 42; console.log(global_this.number(user_id));",
        ),
        (
            "java",
            "java.util.List<String> user_names = java.util.List.of(\"yes\");",
            "pascal",
            "Java.Util.List<String> UserNames = Java.Util.List.Of(\"yes\");",
        ),
        (
            "kotlin",
            "internal fun show() { val user_id = 42; println(user_id) }",
            "pascal",
            "internal fun Show() { val UserId = 42; Println(UserId) }",
        ),
        (
            "scala",
            "inline def show() = { val user_id = 42; println(user_id) }",
            "pascal",
            "inline def Show() = { val UserId = 42; Println(UserId) }",
        ),
        (
            "python",
            "user_id = 42\nif __name__ == '__main__':\n    print(user_id)",
            "pascal",
            "UserId = 42\nif __Name__ == '__main__':\n    Print(UserId)",
        ),
        (
            "python",
            "try:\n    int('no')\nexcept ValueError as myError:\n    print(myError)",
            "snake",
            "try:\n    int('no')\nexcept value_error as my_error:\n    print(my_error)",
        ),
        (
            "sql",
            "SELECT count, user FROM people WHERE id IS NOT NULL;",
            "pascal",
            "SELECT Count, User FROM People WHERE Id IS NOT NULL;",
        ),
    ] {
        assert_eq!(batch(language, input, target), expected, "{input}");
    }
}

#[test]
fn batch_converts_python_import_lists_and_references() {
    for (input, expected) in [
        (
            "from typing import Dict, Optional\nmyData: Optional[Dict[str, int]] = {}\nprint(myData)",
            "from typing import dict, optional\nmy_data: optional[dict[str, int]] = {}\nprint(my_data)",
        ),
        (
            "from typing import (\n    Dict, # names\n    Optional as MaybeValue,\n)\nmyData: MaybeValue[Dict] = {}",
            "from typing import (\n    dict, # names\n    optional as maybe_value,\n)\nmy_data: maybe_value[dict] = {}",
        ),
        (
            "from typing import Dict, \\\r\n    Optional\r\nmyData: Optional[Dict] = {}",
            "from typing import dict, \\\r\n    optional\r\nmy_data: optional[dict] = {}",
        ),
        (
            "import someModule, otherModule as moduleAlias; myData = moduleAlias.read()",
            "import some_module, other_module as module_alias; my_data = module_alias.read()",
        ),
        (
            "import packageName.subModule as someName  # keep\nmyData = someName",
            "import package_name.sub_module as some_name  # keep\nmy_data = some_name",
        ),
        (
            "from .otherModule import FooBar, ReadValue\nmyData = ReadValue(FooBar)",
            "from .other_module import foo_bar, read_value\nmy_data = read_value(foo_bar)",
        ),
    ] {
        assert_eq!(batch("python", input, "snake"), expected, "{input}");
    }
    assert_partial_batch(
        "python",
        "from typing import Dict, Optional",
        "Optional",
        "snake",
        "from typing import Dict, optional",
    );
}

#[test]
fn batch_converts_named_callbacks_like_other_identifiers() {
    for language in ["javascript", "typescript"] {
        for (input, expected) in [
            (
                "const rawValues = ['1','2'].map(parseFloat); console.log(rawValues);",
                "const raw_values = ['1','2'].map(parse_float); console.log(raw_values);",
            ),
            (
                "const rawValues = ['1'].map(/* radix */ parseInt).filter(isFinite);",
                "const raw_values = ['1'].map(/* radix */ parse_int).filter(is_finite);",
            ),
            (
                "const rawValues = ['a'].map(encodeURIComponent).map(decodeURIComponent);",
                "const raw_values = ['a'].map(encode_uri_component).map(decode_uri_component);",
            ),
            (
                "const rawValues = [1, 2].some(isNaN);",
                "const raw_values = [1, 2].some(is_na_n);",
            ),
            (
                "const rawValues = Array.from(['1'], parseFloat);",
                "const raw_values = array.from(['1'], parse_float);",
            ),
        ] {
            assert_eq!(batch(language, input, "snake"), expected, "{input}");
        }
        assert_partial_batch(
            language,
            "['1'].map(parseFloat);",
            "parseFloat",
            "snake",
            "['1'].map(parse_float);",
        );
    }
}

#[test]
fn batch_converts_python_parameter_names_but_keeps_string_keys() {
    for (args, expected_args) in [
        ("readValue(**{'userId':42})", "read_value(**{'userId':42})"),
        (
            "kwargs = {'userId':42}\nreadValue(**kwargs)",
            "kwargs = {'userId':42}\nread_value(**kwargs)",
        ),
        ("readValue(userId=42)", "read_value(user_id=42)"),
    ] {
        let code = format!(
            "def readValue(userId: int):\n    orderCount = userId\n    print(orderCount)\n{args}"
        );
        let expected = format!(
            "def read_value(user_id: int):\n    order_count = user_id\n    print(order_count)\n{expected_args}"
        );
        assert_eq!(batch("python", &code, "snake"), expected);
    }
}

#[test]
fn fixed_target_stabilizes_protected_words_initials_and_json_collisions() {
    let host = MockHost::install();
    host.set_setting("protectedWords", r#"["MySQL"]"#);
    host.set_setting("digitMode", r#""previous""#);
    let input = r#"{"my_sql_client":"my_sql_client","order_no":2,"user_i_d":0,"x_y_z":true,"api_u_r_l":null}"#;
    let expected =
        r#"{"mysqlClient":"my_sql_client","orderNo":2,"userId":0,"xYz":true,"apiUrl":null}"#;
    let mut plugin = OiCamelCase::default();
    for original in [input, expected] {
        host.open_editor(
            "data.json",
            "json",
            original,
            &[(0, 0, 0, original.len() as u32)],
        );
        host.answer_next_prompt(Some(&["camel"]));
        run(&mut plugin, &host, "convert-selection-identifiers");
        assert_eq!(host.editor_text(), expected);
        assert_eq!(host.editor_version(), if original == input { 2 } else { 1 });
    }
    for (original, wanted) in [
        (r#"{"user_i_d":1,"userId":2,"other_key":3}"#, false),
        (r#"{"my_sql_client":1,"mysqlClient":2}"#, true),
    ] {
        let host = MockHost::install();
        if wanted {
            host.set_setting("protectedWords", r#"["MySQL"]"#);
        }
        host.open_editor(
            "data.json",
            "json",
            original,
            &[(0, 0, 0, original.len() as u32)],
        );
        host.answer_next_prompt(Some(&["camel"]));
        run(&mut plugin, &host, "convert-selection-identifiers");
        assert_eq!(host.editor_text(), original);
        assert_eq!(host.editor_version(), 1);
    }
}

#[test]
fn direct_picker_and_batch_use_the_same_stable_spelling() {
    for (command, pick) in [
        ("to-camel", None),
        ("pick", Some("camel:split")),
        ("convert-selection-identifiers", Some("camel")),
    ] {
        let host = MockHost::install();
        host.set_setting("protectedWords", r#"["MySQL"]"#);
        for original in ["my_sql_client", "mysqlClient"] {
            host.open_editor(
                "data.txt",
                "text",
                original,
                &[(0, 0, 0, original.len() as u32)],
            );
            if let Some(choice) = pick {
                host.answer_next_prompt(Some(&[choice]));
            }
            run(&mut OiCamelCase::default(), &host, command);
            assert_eq!(host.editor_text(), "mysqlClient");
            assert_eq!(
                host.editor_version(),
                if original == "mysqlClient" { 1 } else { 2 }
            );
        }
    }
}

#[test]
fn oversized_replacement_has_no_partial_edits_and_reports_limit() {
    let host = MockHost::install();
    let key = "x".repeat(8 * 1024 * 1024);
    let input = format!(r#"{{"first_key":1,"{key}_id":2}}"#);
    host.open_editor(
        "large.json",
        "json",
        &input,
        &[(0, 0, 0, input.len() as u32)],
    );
    host.answer_next_prompt(Some(&["camel"]));
    run(
        &mut OiCamelCase::default(),
        &host,
        "convert-selection-identifiers",
    );
    assert_eq!(host.editor_version(), 1);
    assert_eq!(host.editor_text(), input);
    let notices = host.notifications();
    assert_eq!(notices.len(), 1);
    assert!(notices[0].body.contains("8 MiB"));
}

/// 模拟真实宿主激活。插件重载后才有新的实例，存储与个人键位仍由宿主管理。
fn activated_plugin() -> OiCamelCase {
    let mut plugin = OiCamelCase::default();
    plugin
        .activate(&openidea_plugin::Context {
            plugin_id: "suncall.oi.camelcase".to_owned(),
            plugin_version: "0.2.0".to_owned(),
            api_version: "1.19".to_owned(),
            capabilities: vec![
                "editor.read".into(),
                "editor.write".into(),
                "storage".into(),
            ],
        })
        .unwrap();
    plugin
}

#[test]
fn shortcut_notice_is_localized_once_and_survives_instance_recreation() {
    for (locale, reset) in [("zh-CN", "重置快捷键"), ("en-US", "Reset Shortcuts")] {
        let host = MockHost::install();
        host.set_locale(locale);
        let mut plugin = activated_plugin();
        assert!(host.notifications().is_empty());
        host.open_editor("file.txt", "text", "user_name", &[(0, 2, 0, 2)]);
        run(&mut plugin, &host, "to-camel");
        assert_eq!(host.editor_text(), "userName");
        let notices = host.notifications();
        assert_eq!(notices.len(), 1);
        assert!(notices[0].title.contains("0.2.0"));
        for label in ["N", "B", "K", "U", reset] {
            assert!(notices[0].body.contains(label), "{label}");
        }
        if locale == "zh-CN" {
            for label in ["设置 → 按键映射", "code.cycleCase", "应用"] {
                assert!(notices[0].body.contains(label), "{label}");
            }
        }
        run(&mut plugin, &host, "cycle");
        assert_eq!(host.editor_text(), "UserName");
        run(&mut activated_plugin(), &host, "cycle-legacy");
        assert_eq!(host.editor_text(), "user_name");
        assert_eq!(host.notifications().len(), 1);
        assert_eq!(host.storage().len(), 1);
        assert_eq!(
            host.storage().get("shortcut-notice").map(String::as_str),
            Some("0.2.0")
        );
    }
}

#[test]
fn shortcut_notice_storage_failure_does_not_block_conversion() {
    let host = MockHost::install().with_capabilities(&["editor.read", "editor.write"]);
    host.open_editor("file.txt", "text", "user_name", &[(0, 2, 0, 2)]);
    let mut plugin = activated_plugin();
    run(&mut plugin, &host, "cycle-legacy");
    assert_eq!(host.editor_text(), "USER_NAME");
    assert!(host.storage().is_empty());
    assert!(host.notifications().is_empty());
}
