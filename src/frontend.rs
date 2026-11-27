//! Embeds frontend assets and preserves their installation order.

pub const LANGUAGE_SCRIPT: &str = include_str!("../frontend/scripts/language.js");

fn with_styles(script: &str, stylesheet: &str) -> String {
    // Escape JavaScript template syntax without changing CSS backslashes or interpolation-like text.
    let stylesheet = stylesheet
        .replace('\\', "\\\\")
        .replace('`', "\\`")
        .replace("${", "\\${");
    format!("(() => {{\nconst stylesheet = `{stylesheet}`;\n{script}\n}})();")
}

pub fn initialization_script() -> String {
    // Player layout and window dragging depend on the header measurements.
    [
        include_str!("../frontend/scripts/header.js").to_owned(),
        with_styles(
            include_str!("../frontend/scripts/loading.js"),
            include_str!("../frontend/styles/loading.css"),
        ),
        with_styles(
            include_str!("../frontend/scripts/player.js"),
            include_str!("../frontend/styles/player.css"),
        ),
    ]
    .join("\n")
}

pub fn window_controls_script() -> String {
    with_styles(
        include_str!("../frontend/scripts/window-controls.js"),
        include_str!("../frontend/styles/window-controls.css"),
    )
}
