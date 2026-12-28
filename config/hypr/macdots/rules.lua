-- Juegos a pantalla completa sin esperar al refresco: menos retraso.
hl.window_rule({ name = "juegos-sin-espera", match = { class = "^(steam_app_.*|gamescope)$" }, immediate = true })

-- Las aplicaciones de MacDots abren flotando; Super + V las coloca con las demás.
hl.window_rule({ name = "macdots-apps", match = { class = "^dev\\.macorredor\\.MacDots\\..*$" }, float = true, center = true })

-- Las superficies de MacDots son casi sólidas: desenfocar lo de detrás solo gastaría gráfica.
hl.layer_rule({ name = "macdots", match = { namespace = "^macdots-.*$" }, blur = false })
-- La shell ya anima sus ventanas.
hl.layer_rule({ name = "macdots-sin-animar", match = { namespace = "^macdots-(cube|home|popover|osd|notifications|password|setup)$" }, no_anim = true })
hl.layer_rule({ name = "slurp-sin-animar", match = { namespace = "^selection$" }, no_anim = true })
-- La visita guiada: suaviza el escritorio salvo el hueco de lo que está explicando.
hl.layer_rule({ name = "macdots-visita", match = { namespace = "^macdots-tour$" }, blur = true, ignore_alpha = 0.2, animation = "fade" })
