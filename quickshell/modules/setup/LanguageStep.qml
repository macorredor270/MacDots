import qs.modules.settings
import qs.services

Page {
    title: Macd.language === "en" ? "Language" : `${I18n.tr("settings.language")} · Language`

    Group {
        LanguageGrid {}
    }
}
