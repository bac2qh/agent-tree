use agent_tree::config::Config;

#[test]
fn parse_minimal_config() {
    let toml = r#"
[[sessions]]
name = "test"
project_dir = "/tmp"
prompt = "do something"
"#;
    let config: Config = toml::from_str(toml).unwrap();
    assert_eq!(config.hook_port, 19280); // default
    assert_eq!(config.sessions.len(), 1);
    assert_eq!(config.sessions[0].name, "test");
    assert_eq!(config.sessions[0].group, "default"); // default
    assert!(!config.sessions[0].auto_start); // default false
}

#[test]
fn parse_full_config() {
    let toml = r#"
hook_port = 9999

[[sessions]]
name = "refactor"
project_dir = "/code/proj"
prompt = "refactor auth"
allowed_tools = ["Read", "Edit"]
group = "alpha"
auto_start = true
command = "./mock.sh"
"#;
    let config: Config = toml::from_str(toml).unwrap();
    assert_eq!(config.hook_port, 9999);
    let s = &config.sessions[0];
    assert_eq!(s.name, "refactor");
    assert_eq!(s.allowed_tools, vec!["Read", "Edit"]);
    assert_eq!(s.group, "alpha");
    assert!(s.auto_start);
    assert_eq!(s.command.as_deref(), Some("./mock.sh"));
}

#[test]
fn parse_multiple_sessions() {
    let toml = r#"
[[sessions]]
name = "a"
project_dir = "."
prompt = "do a"
group = "g1"

[[sessions]]
name = "b"
project_dir = "."
prompt = "do b"
group = "g1"

[[sessions]]
name = "c"
project_dir = "."
prompt = "do c"
group = "g2"
"#;
    let config: Config = toml::from_str(toml).unwrap();
    assert_eq!(config.sessions.len(), 3);
    assert_eq!(config.sessions[0].group, "g1");
    assert_eq!(config.sessions[2].group, "g2");
}

#[test]
fn parse_empty_sessions() {
    let toml = r#"
hook_port = 12345
"#;
    let config: Config = toml::from_str(toml).unwrap();
    assert_eq!(config.sessions.len(), 0);
    assert_eq!(config.hook_port, 12345);
}
