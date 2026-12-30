use macdots_proto::settings::Settings;

use crate::{hyprland, monitors, theme};

/// Takes the window settings to Hyprland. `previous` is `None` when the session starts.
pub fn apply(previous: Option<&Settings>, next: &Settings) -> Result<(), String> {
    if !hyprland::is_running() || previous.is_some_and(|previous| same(previous, next)) {
        return Ok(());
    }
    // Only a reload brings back what the configuration says: shadows, keyboard variant...
    let reload = previous.is_some_and(|previous| {
        previous.game_mode && !next.game_mode
            || !previous.kb_layout.is_empty() && next.kb_layout.is_empty()
    });
    if reload {
        hyprland::reload()?;
        theme::apply_border()?;
        monitors::apply_saved()?;
    }
    let change_layout =
        !next.kb_layout.is_empty() && hyprland::keyboard_layout()? != next.kb_layout;
    hyprland::eval(&config(next, change_layout))
}

fn same(a: &Settings, b: &Settings) -> bool {
    a.game_mode == b.game_mode && a.kb_layout == b.kb_layout && config(a, false) == config(b, false)
}

fn config(settings: &Settings, change_layout: bool) -> String {
    let Settings {
        blur,
        blur_size,
        blur_passes,
        gaps_in,
        gaps_out,
        rounding,
        border_size,
        animations,
        mouse_sens,
        natural_scroll,
        kb_layout,
        game_mode,
        ..
    } = settings;
    // `kb_layout` only has letters, digits and ",_-": see `Settings::sanitize`.
    let keyboard = if change_layout {
        let options = if kb_layout.contains(',') {
            "grp:alt_shift_toggle"
        } else {
            ""
        };
        format!("kb_layout = \"{kb_layout}\", kb_variant = \"\", kb_options = \"{options}\", ")
    } else {
        String::new()
    };
    let border_size = border_size.round() as i64;
    if *game_mode {
        return format!(
            "hl.config({{ animations = {{ enabled = false }}, \
             decoration = {{ rounding = 0, blur = {{ enabled = false }}, shadow = {{ enabled = false }} }}, \
             general = {{ gaps_in = 0, gaps_out = 0, border_size = {border_size} }}, \
             input = {{ {keyboard}sensitivity = {mouse_sens:.2}, \
             touchpad = {{ natural_scroll = {natural_scroll} }} }} }})"
        );
    }
    let rounding = rounding.round() as i64;
    let blur_size = blur_size.round() as i64;
    let blur_passes = blur_passes.round() as i64;
    let gaps_in = gaps_in.round() as i64;
    let gaps_out = gaps_out.round() as i64;
    format!(
        "hl.config({{ decoration = {{ rounding = {rounding}, blur = {{ enabled = {blur}, \
         size = {blur_size}, passes = {blur_passes} }} }}, \
         general = {{ gaps_in = {gaps_in}, gaps_out = {gaps_out}, border_size = {border_size} }}, \
         animations = {{ enabled = {animations} }}, \
         input = {{ {keyboard}sensitivity = {mouse_sens:.2}, \
         touchpad = {{ natural_scroll = {natural_scroll} }} }} }})"
    )
}

#[cfg(test)]
mod tests {
    use macdots_proto::settings::Settings;

    use super::{config, same};

    #[test]
    fn writes_the_keyboard_only_when_it_changes() {
        let settings = Settings {
            kb_layout: "us,ru".into(),
            ..Settings::default()
        };
        let lua = config(&settings, true);
        assert!(lua.contains("rounding = 10, blur = { enabled = true, size = 6, passes = 2 }"));
        assert!(lua.contains("kb_layout = \"us,ru\", kb_variant = \"\", kb_options"));
        assert_eq!(lua.matches('{').count(), lua.matches('}').count());
        assert!(!config(&settings, false).contains("kb_"));
    }

    #[test]
    fn a_bar_setting_does_not_reach_hyprland() {
        let default = Settings::default();
        let bar = Settings {
            show_cpu: true,
            ..Settings::default()
        };
        let gaps = Settings {
            gaps_in: 9.0,
            ..Settings::default()
        };
        assert!(same(&default, &bar));
        assert!(!same(&default, &gaps));
    }
}
