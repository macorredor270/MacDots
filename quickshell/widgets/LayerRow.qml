import qs.services

// A protection of the system.
SettingRow {
    id: root

    required property string name
    readonly property var on: Admin.state?.layers?.[name]

    about: Admin.result(name) || I18n.tr(on === null && I18n.has(`security.${name}.missing`) ? `security.${name}.missing` : `security.${name}.about`)
    title: I18n.tr(`security.${name}`)

    Switch {
        checked: root.on ?? false
        enabled: !Admin.working && typeof root.on === "boolean"
        label: root.title

        onToggled: on => Admin.run(root.name, "set_security", {
                layer: root.name,
                on
            })
    }
}
