//! The language server's options. All of them can be in `lsp.xspec-ls.settings`, next to the ones
//! only this extension reads. `initialization_options`, where the server's own had to be until
//! 0.3.0, still works.

use zed_extension_api::serde_json::{Map, Value, json};

/// Read by this extension, to start the server.
const START: [&str; 3] = ["java", "jar", "jvm_args"];
/// Passed on to the server.
const SERVER: [&str; 3] = ["validateDelayMs", "loadExtensions", "reportsDirectories"];

/// The server's defaults. The server keeps what it had for an option that is not sent, so all are
/// sent every time: removing one from the settings then takes effect at once.
fn default(name: &str) -> Value {
    match name {
        "validateDelayMs" => json!(300),
        "loadExtensions" => json!(false),
        _ => json!([]),
    }
}

/// The options to send to the server. `warnings` has a message for each name that has no effect;
/// the server shows them, as an extension has no way to.
pub fn for_server(settings: Option<Value>, initialization_options: Option<Value>) -> Value {
    let settings = object(settings);
    let mut options = object(initialization_options);

    let mut warnings = Vec::new();
    for name in settings.keys() {
        if !START.contains(&name.as_str()) && !SERVER.contains(&name.as_str()) {
            warnings.push(format!(
                "\"{name}\" in lsp.xspec-ls.settings is unknown and has no effect. The options are {}, {}.",
                START.join(", "),
                SERVER.join(", ")
            ));
        }
    }
    for name in options.keys() {
        if START.contains(&name.as_str()) {
            warnings.push(format!(
                "\"{name}\" has no effect in lsp.xspec-ls.initialization_options. Move it to lsp.xspec-ls.settings."
            ));
        } else if !SERVER.contains(&name.as_str()) {
            warnings.push(format!(
                "\"{name}\" in lsp.xspec-ls.initialization_options is unknown and has no effect."
            ));
        }
    }

    for (name, value) in settings {
        if SERVER.contains(&name.as_str()) {
            options.insert(name, value);
        }
    }
    for name in SERVER {
        options.entry(name).or_insert_with(|| default(name));
    }
    options.insert("warnings".into(), warnings.into());
    Value::Object(options)
}

fn object(value: Option<Value>) -> Map<String, Value> {
    match value {
        Some(Value::Object(map)) => map,
        _ => Map::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_sent_for_what_is_not_set() {
        assert_eq!(
            for_server(None, None),
            json!({ "loadExtensions": false, "validateDelayMs": 300, "reportsDirectories": [], "warnings": [] })
        );
    }

    #[test]
    fn server_options_in_settings() {
        let settings = json!({ "java": "/j", "jar": "a.jar", "jvm_args": [], "loadExtensions": true,
            "validateDelayMs": 100, "reportsDirectories": ["out"] });
        assert_eq!(
            for_server(Some(settings), None),
            json!({ "loadExtensions": true, "validateDelayMs": 100, "reportsDirectories": ["out"],
                "warnings": [] })
        );
    }

    #[test]
    fn initialization_options_still_work_and_settings_win() {
        let settings = json!({ "loadExtensions": false });
        let old = json!({ "loadExtensions": true, "validateDelayMs": 100 });
        assert_eq!(
            for_server(Some(settings), Some(old)),
            json!({ "loadExtensions": false, "validateDelayMs": 100, "reportsDirectories": [], "warnings": [] })
        );
    }

    #[test]
    fn unknown_and_misplaced_names() {
        let options = for_server(
            Some(json!({ "loadExtension": true })),
            Some(json!({ "jar": "a.jar", "delay": 1 })),
        );
        let warnings = options["warnings"].as_array().unwrap();
        assert_eq!(warnings.len(), 3, "{warnings:?}");
        for text in [
            "\"loadExtension\" in lsp.xspec-ls.settings is unknown",
            "\"jar\" has no effect in lsp.xspec-ls.initialization_options. Move it",
            "\"delay\" in lsp.xspec-ls.initialization_options is unknown",
        ] {
            assert!(
                warnings.iter().any(|w| w.as_str().unwrap().contains(text)),
                "{text}"
            );
        }
    }
}
