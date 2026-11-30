// SPDX-License-Identifier: Apache-2.0
//! Studio page components. HTML is a generated distribution asset.
use super::markup::{Node, Tag};
pub const PAGE: Node = Node::Element(Tag::Html, &[("lang",Some("ru")),("data-ui-loading",None),("data-theme",Some("iris")),("data-mode",Some("light"))], &[
    Node::Text("\n"),
    Node::Element(Tag::Head, &[], &[
        Node::Text("\n  "),
        Node::Element(Tag::Meta, &[("charset",Some("utf-8"))], &[
        ]),
        Node::Text("\n  "),
        Node::Element(Tag::Meta, &[("name",Some("viewport")),("content",Some("width=device-width, initial-scale=1"))], &[
        ]),
        Node::Text("\n  "),
        Node::Element(Tag::Meta, &[("name",Some("description")),("content",Some("Локальная студия создания озвучки для игр. Реплики, персонажи и голоса в одном рабочем пространстве."))], &[
        ]),
        Node::Text("\n  "),
        Node::Element(Tag::Meta, &[("name",Some("theme-color")),("content",Some("#141715"))], &[
        ]),
        Node::Text("\n  "),
        Node::Element(Tag::Title, &[], &[
            Node::Text("AnyGameVoice — студия озвучки"),
        ]),
        Node::Text("\n  "),
        Node::Element(Tag::Link, &[("rel",Some("icon")),("href",Some("/assets/icon.svg")),("type",Some("image/svg+xml"))], &[
        ]),
        Node::Text("\n  "),
        Node::Element(Tag::Link, &[("rel",Some("stylesheet")),("href",Some("/assets/themes.css?v=0.1.1-11"))], &[
        ]),
        Node::Text("\n  "),
        Node::Element(Tag::Link, &[("rel",Some("stylesheet")),("href",Some("/assets/rust-ui/dialogue.css"))], &[
        ]),
        Node::Text("\n  "),
        Node::Element(Tag::Link, &[("rel",Some("stylesheet")),("href",Some("/assets/studio.css?v=0.1.1-27"))], &[
        ]),
        Node::Text("\n  "),
        Node::Element(Tag::Script, &[("type",Some("module")),("src",Some("/assets/rust-ui-loader.js"))], &[
        ]),
        Node::Text("\n"),
    ]),
    Node::Text("\n"),
    Node::Element(Tag::Body, &[], &[
        Node::Text("\n"),
        Node::Element(Tag::A, &[("class",Some("skip")),("href",Some("#workspace"))], &[
            Node::Text("Перейти к рабочей области"),
        ]),
        Node::Text("\n"),
        Node::Element(Tag::Svg, &[("class",Some("symbols")),("aria-hidden",Some("true")),("xmlns",Some("http://www.w3.org/2000/svg"))], &[
            Node::Text("\n  "),
            Node::Element(Tag::Symbol, &[("id",Some("i-wave")),("viewBox",Some("0 0 24 24"))], &[
                Node::Element(Tag::Path, &[("d",Some("M4 10v4m4-8v12m4-16v20m4-16v12m4-8v4"))], &[
                ]),
            ]),
            Node::Text("\n  "),
            Node::Element(Tag::Symbol, &[("id",Some("i-folder")),("viewBox",Some("0 0 24 24"))], &[
                Node::Element(Tag::Path, &[("d",Some("M3 7a2 2 0 0 1 2-2h5l2 3h7a2 2 0 0 1 2 2v9H3Z"))], &[
                ]),
            ]),
            Node::Text("\n  "),
            Node::Element(Tag::Symbol, &[("id",Some("i-lines")),("viewBox",Some("0 0 24 24"))], &[
                Node::Element(Tag::Path, &[("d",Some("M8 6h13M8 12h13M8 18h9M3 6h.01M3 12h.01M3 18h.01"))], &[
                ]),
            ]),
            Node::Text("\n  "),
            Node::Element(Tag::Symbol, &[("id",Some("i-voices")),("viewBox",Some("0 0 24 24"))], &[
                Node::Element(Tag::Path, &[("d",Some("M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2m18 0v-2a4 4 0 0 0-3-3.87M15 3.13a4 4 0 0 1 0 7.75"))], &[
                ]),
                Node::Element(Tag::Circle, &[("cx",Some("9")),("cy",Some("7")),("r",Some("4"))], &[
                ]),
            ]),
            Node::Text("\n  "),
            Node::Element(Tag::Symbol, &[("id",Some("i-play")),("viewBox",Some("0 0 24 24"))], &[
                Node::Element(Tag::Path, &[("d",Some("m8 5 11 7-11 7Z"))], &[
                ]),
            ]),
            Node::Text("\n  "),
            Node::Element(Tag::Symbol, &[("id",Some("i-arrow")),("viewBox",Some("0 0 24 24"))], &[
                Node::Element(Tag::Path, &[("d",Some("M4 12h15m-6-6 6 6-6 6"))], &[
                ]),
            ]),
            Node::Text("\n  "),
            Node::Element(Tag::Symbol, &[("id",Some("i-check")),("viewBox",Some("0 0 24 24"))], &[
                Node::Element(Tag::Path, &[("d",Some("m5 12 4 4L19 6"))], &[
                ]),
            ]),
            Node::Text("\n  "),
            Node::Element(Tag::Symbol, &[("id",Some("i-download")),("viewBox",Some("0 0 24 24"))], &[
                Node::Element(Tag::Path, &[("d",Some("M12 3v12m-5-5 5 5 5-5M4 16v5h16v-5"))], &[
                ]),
            ]),
            Node::Text("\n  "),
            Node::Element(Tag::Symbol, &[("id",Some("i-settings")),("viewBox",Some("0 0 24 24"))], &[
                Node::Element(Tag::Path, &[("d",Some("M4 7h16M4 17h16"))], &[
                ]),
                Node::Element(Tag::Circle, &[("cx",Some("9")),("cy",Some("7")),("r",Some("3"))], &[
                ]),
                Node::Element(Tag::Circle, &[("cx",Some("16")),("cy",Some("17")),("r",Some("3"))], &[
                ]),
            ]),
            Node::Text("\n  "),
            Node::Element(Tag::Symbol, &[("id",Some("i-clock")),("viewBox",Some("0 0 24 24"))], &[
                Node::Element(Tag::Circle, &[("cx",Some("12")),("cy",Some("12")),("r",Some("9"))], &[
                ]),
                Node::Element(Tag::Path, &[("d",Some("M12 7v5l3 2"))], &[
                ]),
            ]),
            Node::Text("\n  "),
            Node::Element(Tag::Symbol, &[("id",Some("i-plus")),("viewBox",Some("0 0 24 24"))], &[
                Node::Element(Tag::Path, &[("d",Some("M12 5v14M5 12h14"))], &[
                ]),
            ]),
            Node::Text("\n  "),
            Node::Element(Tag::Symbol, &[("id",Some("i-search")),("viewBox",Some("0 0 24 24"))], &[
                Node::Element(Tag::Circle, &[("cx",Some("10.5")),("cy",Some("10.5")),("r",Some("6.5"))], &[
                ]),
                Node::Element(Tag::Path, &[("d",Some("m16 16 5 5"))], &[
                ]),
            ]),
            Node::Text("\n  "),
            Node::Element(Tag::Symbol, &[("id",Some("i-palette")),("viewBox",Some("0 0 24 24"))], &[
                Node::Element(Tag::Path, &[("d",Some("M12 3a9 9 0 1 0 0 18h1a2 2 0 0 0 1-3.7 1.4 1.4 0 0 1 .8-2.6H17A4 4 0 0 0 21 11c0-4.4-4-8-9-8Z"))], &[
                ]),
                Node::Element(Tag::Path, &[("d",Some("M7 10h.01M10 6.5h.01M15 7h.01M17.5 10.5h.01")),("stroke-width",Some("3"))], &[
                ]),
            ]),
            Node::Text("\n  "),
            Node::Element(Tag::Symbol, &[("id",Some("i-close")),("viewBox",Some("0 0 24 24"))], &[
                Node::Element(Tag::Path, &[("d",Some("m6 6 12 12M6 18 18 6"))], &[
                ]),
            ]),
            Node::Text("\n  "),
            Node::Element(Tag::Symbol, &[("id",Some("i-sun")),("viewBox",Some("0 0 24 24"))], &[
                Node::Element(Tag::Circle, &[("cx",Some("12")),("cy",Some("12")),("r",Some("4"))], &[
                ]),
                Node::Element(Tag::Path, &[("d",Some("M12 2v2m0 16v2M2 12h2m16 0h2M5 5l1.5 1.5m11 11L19 19M5 19l1.5-1.5m11-11L19 5"))], &[
                ]),
            ]),
            Node::Text("\n  "),
            Node::Element(Tag::Symbol, &[("id",Some("i-moon")),("viewBox",Some("0 0 24 24"))], &[
                Node::Element(Tag::Path, &[("d",Some("M20 14a8.5 8.5 0 0 1-10-10 9 9 0 1 0 10 10Z"))], &[
                ]),
            ]),
            Node::Text("\n  "),
            Node::Element(Tag::Symbol, &[("id",Some("i-cloud")),("viewBox",Some("0 0 24 24"))], &[
                Node::Element(Tag::Path, &[("d",Some("M6.5 19a4.5 4.5 0 0 1-.8-8.93 6 6 0 0 1 11.54-1.54A5.25 5.25 0 0 1 17.75 19Z"))], &[
                ]),
            ]),
            Node::Text("\n  "),
            Node::Element(Tag::Symbol, &[("id",Some("i-tower")),("viewBox",Some("0 0 24 24"))], &[
                Node::Element(Tag::Rect, &[("x",Some("6")),("y",Some("2.5")),("width",Some("12")),("height",Some("19")),("rx",Some("2"))], &[
                ]),
                Node::Element(Tag::Path, &[("d",Some("M9 7h6m-6 3h6"))], &[
                ]),
                Node::Element(Tag::Circle, &[("cx",Some("12")),("cy",Some("16.5")),("r",Some("1.2"))], &[
                ]),
            ]),
            Node::Text("\n  "),
            Node::Element(Tag::Symbol, &[("id",Some("i-system")),("viewBox",Some("0 0 24 24"))], &[
                Node::Element(Tag::Rect, &[("x",Some("3")),("y",Some("4")),("width",Some("18")),("height",Some("13")),("rx",Some("2"))], &[
                ]),
                Node::Element(Tag::Path, &[("d",Some("M8 21h8m-4-4v4"))], &[
                ]),
            ]),
            Node::Text("\n  "),
            Node::Element(Tag::Symbol, &[("id",Some("i-info")),("viewBox",Some("0 0 24 24"))], &[
                Node::Element(Tag::Circle, &[("cx",Some("12")),("cy",Some("12")),("r",Some("9"))], &[
                ]),
                Node::Element(Tag::Path, &[("d",Some("M12 11v6m0-11v1"))], &[
                ]),
            ]),
            Node::Text("\n"),
        ]),
        Node::Text("\n"),
        Node::Element(Tag::Div, &[("class",Some("app-shell"))], &[
            Node::Text("\n  "),
            Node::Element(Tag::Aside, &[("class",Some("sidebar")),("aria-label",Some("Навигация студии"))], &[
                Node::Text("\n    "),
                Node::Element(Tag::A, &[("class",Some("brand")),("href",Some("/")),("aria-label",Some("AnyGameVoice — главная"))], &[
                    Node::Element(Tag::Span, &[("class",Some("brand-mark"))], &[
                        Node::Element(Tag::Svg, &[], &[
                            Node::Element(Tag::Use, &[("href",Some("#i-wave"))], &[
                            ]),
                        ]),
                    ]),
                    Node::Element(Tag::Span, &[], &[
                        Node::Text("AnyGame"),
                        Node::Element(Tag::Span, &[("class",Some("brand-light"))], &[
                            Node::Text("Voice"),
                        ]),
                        Node::Element(Tag::Small, &[], &[
                            Node::Text("СТУДИЯ ОЗВУЧКИ"),
                        ]),
                    ]),
                ]),
                Node::Text("\n    "),
                Node::Element(Tag::Button, &[("class",Some("new-project")),("id",Some("new-project"))], &[
                    Node::Element(Tag::Svg, &[], &[
                        Node::Element(Tag::Use, &[("href",Some("#i-plus"))], &[
                        ]),
                    ]),
                    Node::Text("Новый проект"),
                ]),
                Node::Text("\n    "),
                Node::Element(Tag::Div, &[("class",Some("nav-caption"))], &[
                    Node::Text("Рабочее пространство"),
                ]),
                Node::Text("\n    "),
                Node::Element(Tag::Nav, &[("class",Some("navigation")),("aria-label",Some("Разделы проекта"))], &[
                    Node::Text("\n      "),
                    Node::Element(Tag::Button, &[("class",Some("nav-item active")),("data-tab",Some("dialogue")),("aria-current",Some("page"))], &[
                        Node::Element(Tag::Svg, &[], &[
                            Node::Element(Tag::Use, &[("href",Some("#i-lines"))], &[
                            ]),
                        ]),
                        Node::Text("Реплики"),
                        Node::Element(Tag::Span, &[("class",Some("nav-count")),("id",Some("nav-lines"))], &[
                            Node::Text("—"),
                        ]),
                    ]),
                    Node::Text("\n      "),
                    Node::Element(Tag::Button, &[("class",Some("nav-item")),("data-tab",Some("voices"))], &[
                        Node::Element(Tag::Svg, &[], &[
                            Node::Element(Tag::Use, &[("href",Some("#i-voices"))], &[
                            ]),
                        ]),
                        Node::Text("Персонажи"),
                        Node::Element(Tag::Span, &[("class",Some("nav-count")),("id",Some("nav-characters"))], &[
                            Node::Text("—"),
                        ]),
                    ]),
                    Node::Text("\n      "),
                    Node::Element(Tag::Button, &[("class",Some("nav-item")),("data-tab",Some("jobs"))], &[
                        Node::Element(Tag::Svg, &[], &[
                            Node::Element(Tag::Use, &[("href",Some("#i-clock"))], &[
                            ]),
                        ]),
                        Node::Text("Генерация"),
                        Node::Element(Tag::Span, &[("id",Some("job-indicator")),("class",Some("nav-dot")),("hidden",None)], &[
                        ]),
                    ]),
                    Node::Text("\n      "),
                    Node::Element(Tag::Button, &[("class",Some("nav-item")),("data-tab",Some("research"))], &[
                        Node::Element(Tag::Svg, &[], &[
                            Node::Element(Tag::Use, &[("href",Some("#i-search"))], &[
                            ]),
                        ]),
                        Node::Text("Исследование"),
                    ]),
                    Node::Text("\n    "),
                ]),
                Node::Text("\n    "),
                Node::Element(Tag::Div, &[("class",Some("sidebar-note"))], &[
                    Node::Element(Tag::Span, &[("class",Some("small-label"))], &[
                        Node::Text("Первый шаг"),
                    ]),
                    Node::Element(Tag::P, &[], &[
                        Node::Text("Дайте каждой реплике свой голос."),
                    ]),
                    Node::Element(Tag::Span, &[], &[
                        Node::Text("Начните с папки игры или учебной сцены."),
                    ]),
                    Node::Element(Tag::Button, &[("class",Some("text-link")),("id",Some("demo-side"))], &[
                        Node::Text("Открыть учебную сцену "),
                        Node::Element(Tag::Span, &[], &[
                            Node::Text("↗"),
                        ]),
                    ]),
                ]),
                Node::Text("\n    "),
                Node::Element(Tag::Button, &[("class",Some("quiet-button help-trigger")),("id",Some("welcome-open")),("type",Some("button")),("aria-haspopup",Some("dialog")),("aria-controls",Some("welcome-dialog"))], &[
                    Node::Element(Tag::Svg, &[], &[
                        Node::Element(Tag::Use, &[("href",Some("#i-settings"))], &[
                        ]),
                    ]),
                    Node::Text("Первый запуск"),
                ]),
                Node::Text("\n    "),
                Node::Element(Tag::Button, &[("class",Some("quiet-button help-trigger")),("id",Some("help-button")),("aria-haspopup",Some("dialog")),("aria-controls",Some("help-dialog"))], &[
                    Node::Element(Tag::Svg, &[], &[
                        Node::Element(Tag::Use, &[("href",Some("#i-info"))], &[
                        ]),
                    ]),
                    Node::Text("Как пользоваться"),
                ]),
                Node::Element(Tag::Div, &[("class",Some("sidebar-bottom"))], &[
                    Node::Element(Tag::Span, &[("class",Some("connection"))], &[
                        Node::Element(Tag::I, &[("id",Some("connection-dot"))], &[
                        ]),
                        Node::Element(Tag::Span, &[("id",Some("connection-label"))], &[
                            Node::Text("Подключение…"),
                        ]),
                    ]),
                    Node::Element(Tag::Span, &[("class",Some("version"))], &[
                        Node::Text("Локальная версия · 0.1.1"),
                    ]),
                ]),
                Node::Text("\n  "),
            ]),
            Node::Text("\n\n  "),
            Node::Element(Tag::Main, &[("id",Some("workspace")),("class",Some("main-area"))], &[
                Node::Text("\n    "),
                Node::Element(Tag::Header, &[("class",Some("topbar"))], &[
                    Node::Element(Tag::Div, &[("class",Some("breadcrumb"))], &[
                        Node::Text("Студия "),
                        Node::Element(Tag::Span, &[], &[
                            Node::Text("/"),
                        ]),
                        Node::Text(" "),
                        Node::Element(Tag::Span, &[("id",Some("crumb"))], &[
                            Node::Text("Новый проект"),
                        ]),
                    ]),
                    Node::Element(Tag::Div, &[("class",Some("topbar-actions"))], &[
                        Node::Element(Tag::Button, &[("class",Some("quiet-button appearance-trigger")),("id",Some("appearance-button")),("aria-haspopup",Some("dialog")),("aria-controls",Some("appearance-dialog"))], &[
                            Node::Element(Tag::Svg, &[], &[
                                Node::Element(Tag::Use, &[("href",Some("#i-palette"))], &[
                                ]),
                            ]),
                            Node::Element(Tag::Span, &[], &[
                                Node::Text("Оформление"),
                            ]),
                            Node::Element(Tag::Span, &[("id",Some("appearance-current")),("class",Some("appearance-current"))], &[
                                Node::Text("Ирис"),
                            ]),
                        ]),
                        Node::Element(Tag::Button, &[("class",Some("quiet-button")),("id",Some("import-project"))], &[
                            Node::Element(Tag::Svg, &[], &[
                                Node::Element(Tag::Use, &[("href",Some("#i-folder"))], &[
                                ]),
                            ]),
                            Node::Text("Открыть проект"),
                        ]),
                        Node::Element(Tag::Button, &[("class",Some("quiet-button")),("id",Some("save-project")),("title",Some("Сохранить проект")),("disabled",None)], &[
                            Node::Element(Tag::Svg, &[], &[
                                Node::Element(Tag::Use, &[("href",Some("#i-download"))], &[
                                ]),
                            ]),
                            Node::Text("Сохранить"),
                        ]),
                    ]),
                ]),
                Node::Text("\n    "),
                Node::Element(Tag::Div, &[("class",Some("content"))], &[
                    Node::Text("\n      "),
                    Node::Element(Tag::Section, &[("class",Some("project-heading")),("aria-labelledby",Some("project-title"))], &[
                        Node::Element(Tag::Div, &[], &[
                            Node::Element(Tag::Div, &[("class",Some("eyebrow"))], &[
                                Node::Element(Tag::Span, &[("class",Some("eyebrow-line"))], &[
                                ]),
                                Node::Element(Tag::Span, &[("id",Some("heading-kicker"))], &[
                                    Node::Text("ВАША ИГРА. ВАШИ ГОЛОСА."),
                                ]),
                            ]),
                            Node::Element(Tag::H1, &[("id",Some("project-title"))], &[
                                Node::Text("Начните новую историю."),
                            ]),
                            Node::Element(Tag::P, &[("id",Some("project-description"))], &[
                                Node::Text("Превратите игровые диалоги в озвучку — на своём компьютере."),
                            ]),
                        ]),
                        Node::Element(Tag::Div, &[("class",Some("project-badge")),("id",Some("engine-badge"))], &[
                            Node::Element(Tag::Svg, &[], &[
                                Node::Element(Tag::Use, &[("href",Some("#i-wave"))], &[
                                ]),
                            ]),
                            Node::Element(Tag::Span, &[], &[
                                Node::Text("Аудиостудия"),
                            ]),
                        ]),
                    ]),
                    Node::Text("\n      "),
                    Node::Element(Tag::Div, &[("id",Some("notice")),("class",Some("notice")),("role",Some("status")),("aria-live",Some("polite")),("hidden",None)], &[
                    ]),
                    Node::Text("\n      "),
                    Node::Element(Tag::Section, &[("class",Some("source-panel")),("aria-label",Some("Выбор игры"))], &[
                        Node::Element(Tag::Div, &[("class",Some("source-icon"))], &[
                            Node::Element(Tag::Svg, &[], &[
                                Node::Element(Tag::Use, &[("href",Some("#i-folder"))], &[
                                ]),
                            ]),
                        ]),
                        Node::Element(Tag::Div, &[("class",Some("source-content"))], &[
                            Node::Element(Tag::Label, &[("for",Some("game-path"))], &[
                                Node::Text("Папка игры"),
                            ]),
                            Node::Element(Tag::Form, &[("id",Some("source-form")),("class",Some("source-form"))], &[
                                Node::Element(Tag::Input, &[("id",Some("game-path")),("type",Some("text")),("placeholder",Some("/home/you/Games/MyGame")),("autocomplete",Some("off")),("spellcheck",Some("false"))], &[
                                ]),
                                Node::Element(Tag::Button, &[("class",Some("button secondary")),("id",Some("extract-button")),("type",Some("submit"))], &[
                                    Node::Text("Открыть игру "),
                                    Node::Element(Tag::Svg, &[], &[
                                        Node::Element(Tag::Use, &[("href",Some("#i-arrow"))], &[
                                        ]),
                                    ]),
                                ]),
                            ]),
                            Node::Element(Tag::Div, &[("class",Some("source-choices"))], &[
                                Node::Element(Tag::Button, &[("class",Some("button secondary")),("id",Some("steam-games")),("type",Some("button"))], &[
                                    Node::Text("Ищем игры…"),
                                ]),
                                Node::Element(Tag::Button, &[("class",Some("button primary")),("id",Some("browse-game")),("type",Some("button"))], &[
                                    Node::Text("Указать папку"),
                                ]),
                            ]),
                            Node::Element(Tag::Div, &[("class",Some("source-help"))], &[
                                Node::Element(Tag::Span, &[("id",Some("source-hint"))], &[
                                    Node::Text("Ищем установленные игры…"),
                                ]),
                                Node::Element(Tag::Button, &[("class",Some("text-link")),("id",Some("demo-button"))], &[
                                    Node::Text("Попробовать на учебной сцене"),
                                ]),
                            ]),
                        ]),
                    ]),
                    Node::Text("\n      "),
                    Node::Element(Tag::Section, &[("class",Some("autopilot")),("aria-labelledby",Some("autopilot-title"))], &[
                        Node::Text("\n        "),
                        Node::Element(Tag::Div, &[("class",Some("autopilot-heading"))], &[
                            Node::Element(Tag::Div, &[], &[
                                Node::Element(Tag::H2, &[("id",Some("autopilot-title"))], &[
                                    Node::Text("От папки до озвучки"),
                                ]),
                                Node::Element(Tag::P, &[], &[
                                    Node::Text("Программа найдёт диалоги, подберёт голос и сохранит результат."),
                                ]),
                            ]),
                            Node::Element(Tag::Button, &[("class",Some("text-link")),("id",Some("setup-button")),("type",Some("button"))], &[
                                Node::Text("Подготовить приложение"),
                            ]),
                            Node::Element(Tag::Label, &[("class",Some("auto-switch"))], &[
                                Node::Element(Tag::Input, &[("id",Some("auto-mode")),("type",Some("checkbox")),("checked",None)], &[
                                ]),
                                Node::Text("Автоматически"),
                            ]),
                        ]),
                        Node::Text("\n        "),
                        Node::Element(Tag::Ol, &[("class",Some("auto-steps")),("aria-label",Some("Этапы подготовки"))], &[
                            Node::Element(Tag::Li, &[("data-step",Some("folder"))], &[
                                Node::Text("Игра"),
                            ]),
                            Node::Element(Tag::Li, &[("data-step",Some("dialogue"))], &[
                                Node::Text("Диалоги"),
                            ]),
                            Node::Element(Tag::Li, &[("data-step",Some("voice"))], &[
                                Node::Text("Голос"),
                            ]),
                            Node::Element(Tag::Li, &[("data-step",Some("synthesis"))], &[
                                Node::Text("Запись"),
                            ]),
                            Node::Element(Tag::Li, &[("data-step",Some("install"))], &[
                                Node::Text("Установка"),
                            ]),
                            Node::Element(Tag::Li, &[("data-step",Some("verify"))], &[
                                Node::Text("Проверка"),
                            ]),
                            Node::Element(Tag::Li, &[("data-step",Some("result"))], &[
                                Node::Text("Результат"),
                            ]),
                        ]),
                        Node::Text("\n        "),
                        Node::Element(Tag::Div, &[("id",Some("auto-status")),("role",Some("status")),("aria-live",Some("polite"))], &[
                            Node::Element(Tag::Strong, &[("id",Some("auto-title"))], &[
                                Node::Text("Выберите папку — начнём автоматически"),
                            ]),
                            Node::Element(Tag::P, &[("id",Some("auto-detail"))], &[
                                Node::Text("Для Ren’Py и Lost Coast установим и проверим мод. Для RPG Maker и Godot подготовим аудиофайлы."),
                            ]),
                        ]),
                        Node::Text("\n        "),
                        Node::Element(Tag::Div, &[("id",Some("auto-choices")),("class",Some("auto-choices")),("hidden",None)], &[
                        ]),
                        Node::Text("\n        "),
                        Node::Element(Tag::Button, &[("class",Some("text-link")),("id",Some("auto-retry")),("type",Some("button")),("hidden",None)], &[
                            Node::Text("Продолжить автоматически"),
                        ]),
                        Node::Text("\n      "),
                    ]),
                    Node::Text("\n      "),
                    Node::Element(Tag::Details, &[("class",Some("model-overview")),("id",Some("model-overview")),("aria-labelledby",Some("model-overview-title"))], &[
                        Node::Element(Tag::Summary, &[], &[
                            Node::Text("Модели и возможности вашего компьютера"),
                        ]),
                        Node::Text("\n        "),
                        Node::Element(Tag::Div, &[("class",Some("model-overview-heading"))], &[
                            Node::Element(Tag::Div, &[], &[
                                Node::Element(Tag::H2, &[("id",Some("model-overview-title"))], &[
                                    Node::Text("Модели для вашего компьютера"),
                                ]),
                                Node::Element(Tag::P, &[("id",Some("machine-summary")),("role",Some("status"))], &[
                                    Node::Text("Проверяем ресурсы…"),
                                ]),
                                Node::Element(Tag::P, &[], &[
                                    Node::Text("Рекомендации доступны до выбора игры. Автоматический режим использует обычный голос Piper; выберите модель вручную, если нужен другой вариант."),
                                ]),
                            ]),
                            Node::Element(Tag::Button, &[("class",Some("button secondary")),("id",Some("choose-models")),("aria-haspopup",Some("dialog")),("aria-controls",Some("model-picker"))], &[
                                Node::Text("Выбрать модели "),
                                Node::Element(Tag::Svg, &[], &[
                                    Node::Element(Tag::Use, &[("href",Some("#i-settings"))], &[
                                    ]),
                                ]),
                            ]),
                        ]),
                        Node::Text("\n        "),
                        Node::Element(Tag::Div, &[("class",Some("model-overview-columns"))], &[
                            Node::Element(Tag::Div, &[], &[
                                Node::Element(Tag::Span, &[], &[
                                    Node::Text("Озвучка"),
                                ]),
                                Node::Element(Tag::Strong, &[("id",Some("recommended-voice"))], &[
                                    Node::Text("Подбираем…"),
                                ]),
                                Node::Element(Tag::Small, &[("id",Some("recommended-voice-note"))], &[
                                ]),
                            ]),
                            Node::Element(Tag::Div, &[], &[
                                Node::Element(Tag::Span, &[], &[
                                    Node::Text("Исследование игры"),
                                ]),
                                Node::Element(Tag::Strong, &[("id",Some("recommended-research"))], &[
                                    Node::Text("Подбираем…"),
                                ]),
                                Node::Element(Tag::Small, &[("id",Some("recommended-research-note"))], &[
                                ]),
                            ]),
                            Node::Element(Tag::Div, &[], &[
                                Node::Element(Tag::Span, &[], &[
                                    Node::Text("Ориентир по памяти"),
                                ]),
                                Node::Element(Tag::Strong, &[("id",Some("model-class"))], &[
                                ]),
                                Node::Element(Tag::Small, &[("id",Some("model-upper"))], &[
                                ]),
                            ]),
                        ]),
                        Node::Text("\n        "),
                        Node::Element(Tag::P, &[("class",Some("model-estimate-note")),("id",Some("model-estimate-note"))], &[
                        ]),
                        Node::Text("\n      "),
                    ]),
                    Node::Text("\n      "),
                    Node::Element(Tag::Div, &[("class",Some("workspace-grid"))], &[
                        Node::Text("\n        "),
                        Node::Element(Tag::Div, &[("class",Some("editor-column"))], &[
                            Node::Text("\n          "),
                            Node::Element(Tag::Section, &[("class",Some("project-stats")),("aria-label",Some("Состав проекта"))], &[
                                Node::Element(Tag::Div, &[], &[
                                    Node::Element(Tag::Span, &[("class",Some("stat-label"))], &[
                                        Node::Text("Реплики"),
                                    ]),
                                    Node::Element(Tag::Strong, &[("id",Some("stat-lines"))], &[
                                        Node::Text("—"),
                                    ]),
                                ]),
                                Node::Element(Tag::Div, &[], &[
                                    Node::Element(Tag::Span, &[("class",Some("stat-label"))], &[
                                        Node::Text("Персонажи"),
                                    ]),
                                    Node::Element(Tag::Strong, &[("id",Some("stat-characters"))], &[
                                        Node::Text("—"),
                                    ]),
                                ]),
                                Node::Element(Tag::Div, &[], &[
                                    Node::Element(Tag::Span, &[("class",Some("stat-label"))], &[
                                        Node::Text("Исходные файлы"),
                                    ]),
                                    Node::Element(Tag::Strong, &[("id",Some("stat-files"))], &[
                                        Node::Text("—"),
                                    ]),
                                ]),
                                Node::Element(Tag::Div, &[("class",Some("stats-note"))], &[
                                    Node::Element(Tag::Span, &[("class",Some("status-dot"))], &[
                                    ]),
                                    Node::Element(Tag::Span, &[("id",Some("project-state"))], &[
                                        Node::Text("Ожидает игру"),
                                    ]),
                                ]),
                            ]),
                            Node::Text("\n          "),
                            Node::Element(Tag::Section, &[("class",Some("editor-panel")),("id",Some("dialogue-panel")),("aria-labelledby",Some("dialogue-title"))], &[
                                Node::Text("\n            "),
                                Node::Element(Tag::Div, &[("class",Some("panel-heading"))], &[
                                    Node::Element(Tag::Div, &[], &[
                                        Node::Element(Tag::H2, &[("id",Some("dialogue-title"))], &[
                                            Node::Text("Реплики"),
                                        ]),
                                        Node::Element(Tag::Span, &[("class",Some("panel-subtitle")),("id",Some("dialogue-caption"))], &[
                                            Node::Text("Здесь начинается озвучка"),
                                        ]),
                                    ]),
                                    Node::Element(Tag::Div, &[("class",Some("segmented")),("aria-label",Some("Режим просмотра"))], &[
                                        Node::Element(Tag::Button, &[("class",Some("selected")),("data-view",Some("all"))], &[
                                            Node::Text("Все"),
                                        ]),
                                        Node::Element(Tag::Button, &[("data-view",Some("ready"))], &[
                                            Node::Text("Готовые "),
                                            Node::Element(Tag::Span, &[("id",Some("ready-count"))], &[
                                                Node::Text("0"),
                                            ]),
                                        ]),
                                    ]),
                                ]),
                                Node::Text("\n            "),
                                Node::Element(Tag::Div, &[("class",Some("table-toolbar")),("id",Some("table-toolbar")),("hidden",None)], &[
                                    Node::Element(Tag::Div, &[("class",Some("search-field"))], &[
                                        Node::Element(Tag::Svg, &[], &[
                                            Node::Element(Tag::Use, &[("href",Some("#i-search"))], &[
                                            ]),
                                        ]),
                                        Node::Element(Tag::Input, &[("type",Some("search")),("id",Some("line-search")),("placeholder",Some("Поиск по репликам…")),("aria-label",Some("Поиск по репликам"))], &[
                                        ]),
                                    ]),
                                    Node::Element(Tag::Select, &[("id",Some("speaker-filter")),("aria-label",Some("Фильтр по персонажу"))], &[
                                        Node::Element(Tag::Option, &[("value",Some(""))], &[
                                            Node::Text("Все персонажи"),
                                        ]),
                                    ]),
                                ]),
                                Node::Text("\n            "),
                                Node::Element(Tag::Div, &[("class",Some("empty-state")),("id",Some("empty-state"))], &[
                                    Node::Element(Tag::Div, &[("class",Some("empty-art")),("aria-hidden",Some("true"))], &[
                                        Node::Element(Tag::Span, &[], &[
                                        ]),
                                        Node::Element(Tag::Span, &[], &[
                                        ]),
                                        Node::Element(Tag::Span, &[], &[
                                        ]),
                                        Node::Element(Tag::Span, &[], &[
                                        ]),
                                        Node::Element(Tag::Span, &[], &[
                                        ]),
                                        Node::Element(Tag::Span, &[], &[
                                        ]),
                                        Node::Element(Tag::Span, &[], &[
                                        ]),
                                        Node::Element(Tag::Span, &[], &[
                                        ]),
                                        Node::Element(Tag::Span, &[], &[
                                        ]),
                                        Node::Element(Tag::Span, &[], &[
                                        ]),
                                        Node::Element(Tag::Span, &[], &[
                                        ]),
                                        Node::Element(Tag::Span, &[], &[
                                        ]),
                                        Node::Element(Tag::Span, &[], &[
                                        ]),
                                        Node::Element(Tag::Span, &[], &[
                                        ]),
                                        Node::Element(Tag::Span, &[], &[
                                        ]),
                                    ]),
                                    Node::Element(Tag::H3, &[], &[
                                        Node::Text("У каждой истории есть голос"),
                                    ]),
                                    Node::Element(Tag::P, &[], &[
                                        Node::Text("Откройте папку игры. Мы найдём диалоги и соберём персонажей в одном месте."),
                                    ]),
                                    Node::Element(Tag::Button, &[("class",Some("button secondary")),("id",Some("demo-empty"))], &[
                                        Node::Text("Изучить учебную сцену "),
                                        Node::Element(Tag::Svg, &[], &[
                                            Node::Element(Tag::Use, &[("href",Some("#i-arrow"))], &[
                                            ]),
                                        ]),
                                    ]),
                                    Node::Element(Tag::Span, &[("class",Some("empty-footnote"))], &[
                                        Node::Text("Исходные файлы игры не изменяются"),
                                    ]),
                                ]),
                                Node::Text("\n            "),
                                Node::Element(Tag::Div, &[("class",Some("table-wrap")),("id",Some("table-wrap")),("hidden",None)], &[
                                    Node::Element(Tag::Table, &[], &[
                                        Node::Element(Tag::Thead, &[], &[
                                            Node::Element(Tag::Tr, &[], &[
                                                Node::Element(Tag::Th, &[("class",Some("number-column")),("scope",Some("col"))], &[
                                                    Node::Text("№"),
                                                ]),
                                                Node::Element(Tag::Th, &[("scope",Some("col"))], &[
                                                    Node::Text("Персонаж"),
                                                ]),
                                                Node::Element(Tag::Th, &[("scope",Some("col"))], &[
                                                    Node::Text("Текст реплики"),
                                                ]),
                                                Node::Element(Tag::Th, &[("scope",Some("col"))], &[
                                                    Node::Text("Статус"),
                                                ]),
                                                Node::Element(Tag::Th, &[("scope",Some("col"))], &[
                                                    Node::Element(Tag::Span, &[("class",Some("sr-only"))], &[
                                                        Node::Text("Прослушивание"),
                                                    ]),
                                                ]),
                                            ]),
                                        ]),
                                        Node::Element(Tag::Tbody, &[("id",Some("dialogue-body"))], &[
                                        ]),
                                    ]),
                                    Node::Element(Tag::Div, &[("class",Some("no-matches")),("id",Some("no-matches")),("hidden",None)], &[
                                        Node::Text("По этому запросу реплик нет."),
                                    ]),
                                ]),
                                Node::Text("\n            "),
                                Node::Element(Tag::Footer, &[("class",Some("table-footer")),("id",Some("table-footer")),("hidden",None)], &[
                                    Node::Element(Tag::Span, &[("id",Some("page-label"))], &[
                                    ]),
                                    Node::Element(Tag::Div, &[], &[
                                        Node::Element(Tag::Button, &[("class",Some("page-button")),("id",Some("previous-page")),("aria-label",Some("Предыдущая страница"))], &[
                                            Node::Text("←"),
                                        ]),
                                        Node::Element(Tag::Button, &[("class",Some("page-button")),("id",Some("next-page")),("aria-label",Some("Следующая страница"))], &[
                                            Node::Text("→"),
                                        ]),
                                    ]),
                                ]),
                                Node::Text("\n          "),
                            ]),
                            Node::Text("\n          "),
                            Node::Element(Tag::Section, &[("class",Some("editor-panel")),("id",Some("voices-panel")),("aria-labelledby",Some("voices-title")),("hidden",None)], &[
                                Node::Element(Tag::Div, &[("class",Some("panel-heading"))], &[
                                    Node::Element(Tag::Div, &[], &[
                                        Node::Element(Tag::H2, &[("id",Some("voices-title"))], &[
                                            Node::Text("Голоса персонажей"),
                                        ]),
                                        Node::Element(Tag::Span, &[("class",Some("panel-subtitle"))], &[
                                            Node::Text("Свой голос для каждого участника истории"),
                                        ]),
                                    ]),
                                    Node::Element(Tag::Svg, &[("class",Some("heading-icon"))], &[
                                        Node::Element(Tag::Use, &[("href",Some("#i-voices"))], &[
                                        ]),
                                    ]),
                                ]),
                                Node::Element(Tag::Div, &[("id",Some("characters-list")),("class",Some("characters-list"))], &[
                                    Node::Element(Tag::P, &[("class",Some("muted"))], &[
                                        Node::Text("Сначала откройте игру с диалогами."),
                                    ]),
                                ]),
                            ]),
                            Node::Text("\n          "),
                            Node::Element(Tag::Section, &[("class",Some("editor-panel")),("id",Some("jobs-panel")),("aria-labelledby",Some("jobs-title")),("hidden",None)], &[
                                Node::Element(Tag::Div, &[("class",Some("panel-heading"))], &[
                                    Node::Element(Tag::Div, &[], &[
                                        Node::Element(Tag::H2, &[("id",Some("jobs-title"))], &[
                                            Node::Text("Генерация озвучки"),
                                        ]),
                                        Node::Element(Tag::Span, &[("class",Some("panel-subtitle"))], &[
                                            Node::Text("Результаты и ошибки текущего запуска"),
                                        ]),
                                    ]),
                                    Node::Element(Tag::Svg, &[("class",Some("heading-icon"))], &[
                                        Node::Element(Tag::Use, &[("href",Some("#i-clock"))], &[
                                        ]),
                                    ]),
                                ]),
                                Node::Element(Tag::Div, &[("id",Some("jobs-content")),("class",Some("jobs-content"))], &[
                                    Node::Element(Tag::Div, &[("class",Some("job-empty"))], &[
                                        Node::Element(Tag::H3, &[], &[
                                            Node::Text("Студия готова к записи"),
                                        ]),
                                        Node::Element(Tag::P, &[], &[
                                            Node::Text("Откройте игру, выберите модель голоса и запустите генерацию."),
                                        ]),
                                    ]),
                                ]),
                            ]),
                            Node::Text("\n          "),
                            Node::Element(Tag::Section, &[("class",Some("editor-panel research-panel")),("id",Some("research-panel")),("aria-labelledby",Some("research-title")),("hidden",None)], &[
                                Node::Text("\n            "),
                                Node::Element(Tag::Div, &[("class",Some("panel-heading"))], &[
                                    Node::Element(Tag::Div, &[], &[
                                        Node::Element(Tag::H2, &[("id",Some("research-title"))], &[
                                            Node::Text("Исследование игры"),
                                        ]),
                                        Node::Element(Tag::Span, &[("class",Some("panel-subtitle"))], &[
                                            Node::Text("Русский дубляж, актёры и реплики для сравнения"),
                                        ]),
                                    ]),
                                    Node::Element(Tag::Svg, &[("class",Some("heading-icon"))], &[
                                        Node::Element(Tag::Use, &[("href",Some("#i-search"))], &[
                                        ]),
                                    ]),
                                ]),
                                Node::Text("\n            "),
                                Node::Element(Tag::Div, &[("class",Some("research-content"))], &[
                                    Node::Text("\n              "),
                                    Node::Element(Tag::P, &[("class",Some("research-intro"))], &[
                                        Node::Text("Сначала найдём существующую озвучку и проверим, кто говорит за персонажа. Затем добавим образец голоса и сравним результат на репликах игры."),
                                    ]),
                                    Node::Text("\n              "),
                                    Node::Element(Tag::Form, &[("id",Some("research-form"))], &[
                                        Node::Text("\n                "),
                                        Node::Element(Tag::Label, &[("for",Some("research-title-input"))], &[
                                            Node::Text("Название игры и дополнения"),
                                        ]),
                                        Node::Element(Tag::Input, &[("id",Some("research-title-input")),("maxlength",Some("200")),("placeholder",Some("Например, Cyberpunk 2077: Phantom Liberty")),("required",None)], &[
                                        ]),
                                        Node::Text("\n                "),
                                        Node::Element(Tag::Label, &[("for",Some("research-model"))], &[
                                            Node::Text("Модель исследования"),
                                        ]),
                                        Node::Element(Tag::Select, &[("id",Some("research-model"))], &[
                                            Node::Element(Tag::Option, &[("value",Some(""))], &[
                                                Node::Text("Сначала откройте игру"),
                                            ]),
                                        ]),
                                        Node::Element(Tag::P, &[("class",Some("field-hint")),("id",Some("research-model-help"))], &[
                                        ]),
                                        Node::Text("\n                "),
                                        Node::Element(Tag::Div, &[("id",Some("research-key-field")),("hidden",None)], &[
                                            Node::Element(Tag::Label, &[("for",Some("research-key"))], &[
                                                Node::Text("API-ключ провайдера"),
                                            ]),
                                            Node::Element(Tag::Input, &[("id",Some("research-key")),("type",Some("password")),("maxlength",Some("4096")),("autocomplete",Some("off")),("spellcheck",Some("false"))], &[
                                            ]),
                                            Node::Element(Tag::P, &[("class",Some("field-hint"))], &[
                                                Node::Text("Ключ хранится только до перезагрузки страницы. Если он уже настроен для OpenRouter или сервер принимает запросы без ключа, оставьте поле пустым."),
                                            ]),
                                        ]),
                                        Node::Text("\n                "),
                                        Node::Element(Tag::Label, &[("for",Some("research-search"))], &[
                                            Node::Text("Источники"),
                                        ]),
                                        Node::Element(Tag::Select, &[("id",Some("research-search"))], &[
                                            Node::Element(Tag::Option, &[("value",Some("none"))], &[
                                                Node::Text("Мой источник · без интернет-поиска"),
                                            ]),
                                        ]),
                                        Node::Element(Tag::P, &[("class",Some("field-hint")),("id",Some("research-search-help"))], &[
                                            Node::Text("При поиске сервис получит название игры. Файлы игры и образцы речи не отправляются."),
                                        ]),
                                        Node::Text("\n                "),
                                        Node::Element(Tag::Details, &[("id",Some("provided-source")),("open",None)], &[
                                            Node::Element(Tag::Summary, &[], &[
                                                Node::Text("Добавить свой источник"),
                                            ]),
                                            Node::Element(Tag::Label, &[("for",Some("research-source-url"))], &[
                                                Node::Text("Ссылка на сведения о дубляже"),
                                            ]),
                                            Node::Element(Tag::Input, &[("id",Some("research-source-url")),("type",Some("url")),("maxlength",Some("2000")),("placeholder",Some("https://…"))], &[
                                            ]),
                                            Node::Element(Tag::Label, &[("for",Some("research-source-text"))], &[
                                                Node::Text("Выдержка из источника"),
                                            ]),
                                            Node::Element(Tag::Textarea, &[("id",Some("research-source-text")),("rows",Some("4")),("maxlength",Some("4000")),("placeholder",Some("Укажите персонажа и актёра вместе с текстом, который это подтверждает."))], &[
                                            ]),
                                            Node::Element(Tag::P, &[("class",Some("field-hint"))], &[
                                                Node::Text("Используется текст выдержки. Страница по ссылке автоматически не скачивается."),
                                            ]),
                                        ]),
                                        Node::Text("\n                "),
                                        Node::Element(Tag::Button, &[("class",Some("button primary")),("id",Some("run-research")),("type",Some("submit")),("disabled",None)], &[
                                            Node::Element(Tag::Svg, &[], &[
                                                Node::Element(Tag::Use, &[("href",Some("#i-search"))], &[
                                                ]),
                                            ]),
                                            Node::Text("Исследовать игру"),
                                        ]),
                                        Node::Element(Tag::P, &[("class",Some("field-hint")),("id",Some("research-state")),("role",Some("status")),("aria-live",Some("polite"))], &[
                                            Node::Text("Откройте игру, чтобы подобрать модель."),
                                        ]),
                                        Node::Text("\n              "),
                                    ]),
                                    Node::Text("\n              "),
                                    Node::Element(Tag::Div, &[("id",Some("research-results")),("hidden",None)], &[
                                    ]),
                                    Node::Text("\n              "),
                                    Node::Element(Tag::Section, &[("class",Some("reference-section")),("aria-labelledby",Some("reference-title"))], &[
                                        Node::Element(Tag::H3, &[("id",Some("reference-title"))], &[
                                            Node::Text("Образец голоса актёра"),
                                        ]),
                                        Node::Element(Tag::P, &[], &[
                                            Node::Text("Добавьте чистую русскую речь без музыки. Сходство зависит от образца и модели; проверим его пробной записью."),
                                        ]),
                                        Node::Text("\n                "),
                                        Node::Element(Tag::Form, &[("id",Some("reference-form"))], &[
                                            Node::Element(Tag::Div, &[("class",Some("field-pair"))], &[
                                                Node::Element(Tag::Div, &[], &[
                                                    Node::Element(Tag::Label, &[("for",Some("reference-character"))], &[
                                                        Node::Text("Персонаж"),
                                                    ]),
                                                    Node::Element(Tag::Select, &[("id",Some("reference-character"))], &[
                                                        Node::Element(Tag::Option, &[("value",Some(""))], &[
                                                            Node::Text("Нужны извлечённые персонажи"),
                                                        ]),
                                                    ]),
                                                ]),
                                                Node::Element(Tag::Div, &[], &[
                                                    Node::Element(Tag::Label, &[("for",Some("reference-actor"))], &[
                                                        Node::Text("Актёр"),
                                                    ]),
                                                    Node::Element(Tag::Input, &[("id",Some("reference-actor")),("maxlength",Some("120")),("placeholder",Some("Имя из источника"))], &[
                                                    ]),
                                                ]),
                                            ]),
                                            Node::Element(Tag::Label, &[("for",Some("reference-path"))], &[
                                                Node::Text("Локальный WAV · 6–120 секунд"),
                                            ]),
                                            Node::Element(Tag::Input, &[("id",Some("reference-path")),("placeholder",Some("/путь/к/образцу.wav")),("required",None)], &[
                                            ]),
                                            Node::Element(Tag::Label, &[("class",Some("reference-cap"))], &[
                                                Node::Element(Tag::Input, &[("id",Some("reference-protected")),("type",Some("checkbox"))], &[
                                                ]),
                                                Node::Text(" Образец из прежней русской озвучки персонажа · сила по умолчанию 95%"),
                                            ]),
                                            Node::Element(Tag::Button, &[("class",Some("button secondary")),("id",Some("apply-reference")),("type",Some("submit")),("disabled",None)], &[
                                                Node::Text("Проверить и назначить образец"),
                                            ]),
                                            Node::Element(Tag::P, &[("class",Some("field-hint")),("id",Some("reference-state")),("role",Some("status")),("aria-live",Some("polite"))], &[
                                            ]),
                                        ]),
                                        Node::Text("\n              "),
                                    ]),
                                    Node::Text("\n            "),
                                ]),
                                Node::Text("\n          "),
                            ]),
                            Node::Text("\n          "),
                            Node::Element(Tag::Div, &[("class",Some("workflow-note"))], &[
                                Node::Element(Tag::Svg, &[], &[
                                    Node::Element(Tag::Use, &[("href",Some("#i-info"))], &[
                                    ]),
                                ]),
                                Node::Element(Tag::P, &[], &[
                                    Node::Text("Ren’Py и Lost Coast: установка и проверка мода. RPG Maker и Godot: создание аудиофайлов. Подробности — в «Как пользоваться»."),
                                ]),
                            ]),
                            Node::Text("\n        "),
                        ]),
                        Node::Text("\n        "),
                        Node::Element(Tag::Aside, &[("class",Some("settings-panel")),("aria-labelledby",Some("settings-title"))], &[
                            Node::Text("\n          "),
                            Node::Element(Tag::Div, &[("class",Some("settings-heading"))], &[
                                Node::Element(Tag::Svg, &[], &[
                                    Node::Element(Tag::Use, &[("href",Some("#i-settings"))], &[
                                    ]),
                                ]),
                                Node::Element(Tag::H2, &[("id",Some("settings-title"))], &[
                                    Node::Text("Озвучка"),
                                ]),
                            ]),
                            Node::Text("\n          "),
                            Node::Element(Tag::Div, &[("class",Some("settings-scroll"))], &[
                                Node::Element(Tag::Details, &[("class",Some("manual-settings")),("id",Some("manual-settings"))], &[
                                    Node::Element(Tag::Summary, &[], &[
                                        Node::Text("Настроить вручную"),
                                    ]),
                                    Node::Element(Tag::Div, &[("class",Some("settings-section"))], &[
                                        Node::Element(Tag::Label, &[("for",Some("renpy-sdk"))], &[
                                            Node::Text("Ren’Py SDK"),
                                        ]),
                                        Node::Element(Tag::Input, &[("id",Some("renpy-sdk")),("type",Some("text")),("placeholder",Some("Найдём установленный SDK автоматически")),("autocomplete",Some("off")),("spellcheck",Some("false"))], &[
                                        ]),
                                        Node::Element(Tag::Button, &[("class",Some("text-link")),("id",Some("browse-sdk")),("type",Some("button"))], &[
                                            Node::Text("Выбрать папку SDK…"),
                                        ]),
                                        Node::Element(Tag::P, &[("class",Some("field-hint"))], &[
                                            Node::Text("Нужен для установки мода Ren’Py. Укажите папку с renpy.sh. Если SDK уже установлен в tools приложения, путь вводить не нужно."),
                                        ]),
                                    ]),
                                    Node::Text("\n          "),
                                    Node::Element(Tag::Div, &[("class",Some("settings-section"))], &[
                                        Node::Element(Tag::Div, &[("class",Some("field-label"))], &[
                                            Node::Element(Tag::Label, &[("for",Some("tts-engine"))], &[
                                                Node::Text("Синтез речи"),
                                            ]),
                                            Node::Element(Tag::Span, &[("class",Some("tiny-tag"))], &[
                                                Node::Text("ЛОКАЛЬНО"),
                                            ]),
                                        ]),
                                        Node::Element(Tag::Select, &[("id",Some("tts-engine"))], &[
                                            Node::Element(Tag::Option, &[("value",Some("piper"))], &[
                                                Node::Text("Piper · быстрый синтез"),
                                            ]),
                                            Node::Element(Tag::Option, &[("value",Some("xtts"))], &[
                                                Node::Text("XTTS · образец голоса"),
                                            ]),
                                            Node::Element(Tag::Option, &[("value",Some("silero"))], &[
                                                Node::Text("Silero"),
                                            ]),
                                            Node::Element(Tag::Option, &[("value",Some("bark"))], &[
                                                Node::Text("Bark"),
                                            ]),
                                        ]),
                                        Node::Element(Tag::P, &[("class",Some("field-hint")),("id",Some("engine-hint"))], &[
                                            Node::Text("Проверяем доступные движки…"),
                                        ]),
                                        Node::Text("\n          "),
                                        Node::Element(Tag::Label, &[("for",Some("voice-select"))], &[
                                            Node::Text("Основной голос"),
                                        ]),
                                        Node::Element(Tag::Select, &[("id",Some("voice-select"))], &[
                                            Node::Element(Tag::Option, &[("value",Some(""))], &[
                                                Node::Text("Указать путь к модели"),
                                            ]),
                                        ]),
                                        Node::Element(Tag::Input, &[("type",Some("text")),("id",Some("voice-path")),("aria-label",Some("Путь к модели голоса")),("placeholder",Some("/путь/к/голосу.onnx")),("autocomplete",Some("off")),("spellcheck",Some("false"))], &[
                                        ]),
                                        Node::Element(Tag::P, &[("class",Some("field-hint")),("id",Some("voice-hint"))], &[
                                            Node::Text("Для Piper нужны .onnx и .onnx.json рядом."),
                                        ]),
                                        Node::Text("\n          "),
                                        Node::Element(Tag::Div, &[("class",Some("field-pair"))], &[
                                            Node::Element(Tag::Div, &[], &[
                                                Node::Element(Tag::Label, &[("for",Some("voice-language"))], &[
                                                    Node::Text("Язык речи"),
                                                ]),
                                                Node::Element(Tag::Select, &[("id",Some("voice-language"))], &[
                                                    Node::Element(Tag::Option, &[("value",Some("ru"))], &[
                                                        Node::Text("Русский"),
                                                    ]),
                                                    Node::Element(Tag::Option, &[("value",Some("en"))], &[
                                                        Node::Text("English"),
                                                    ]),
                                                    Node::Element(Tag::Option, &[("value",Some("de"))], &[
                                                        Node::Text("Deutsch"),
                                                    ]),
                                                    Node::Element(Tag::Option, &[("value",Some("fr"))], &[
                                                        Node::Text("Français"),
                                                    ]),
                                                    Node::Element(Tag::Option, &[("value",Some("es"))], &[
                                                        Node::Text("Español"),
                                                    ]),
                                                    Node::Element(Tag::Option, &[("value",Some("ja"))], &[
                                                        Node::Text("日本語"),
                                                    ]),
                                                ]),
                                            ]),
                                            Node::Element(Tag::Div, &[], &[
                                                Node::Element(Tag::Label, &[("for",Some("voice-emotion"))], &[
                                                    Node::Text("Подача"),
                                                ]),
                                                Node::Element(Tag::Select, &[("id",Some("voice-emotion"))], &[
                                                    Node::Element(Tag::Option, &[("value",Some("neutral"))], &[
                                                        Node::Text("Обычная"),
                                                    ]),
                                                    Node::Element(Tag::Option, &[("value",Some("happy"))], &[
                                                        Node::Text("Бодрая"),
                                                    ]),
                                                    Node::Element(Tag::Option, &[("value",Some("sad"))], &[
                                                        Node::Text("Спокойная"),
                                                    ]),
                                                    Node::Element(Tag::Option, &[("value",Some("angry"))], &[
                                                        Node::Text("Резкая"),
                                                    ]),
                                                    Node::Element(Tag::Option, &[("value",Some("whisper"))], &[
                                                        Node::Text("Тихая"),
                                                    ]),
                                                    Node::Element(Tag::Option, &[("value",Some("shouting"))], &[
                                                        Node::Text("Громкая"),
                                                    ]),
                                                ]),
                                            ]),
                                        ]),
                                        Node::Element(Tag::P, &[("class",Some("field-hint"))], &[
                                            Node::Text("Язык модели должен совпадать с текстом. Подача Piper меняет темп и вариативность."),
                                        ]),
                                    ]),
                                    Node::Text("\n          "),
                                    Node::Element(Tag::Div, &[("class",Some("settings-section"))], &[
                                        Node::Element(Tag::Div, &[("class",Some("section-label"))], &[
                                            Node::Element(Tag::Span, &[("class",Some("small-label"))], &[
                                                Node::Text("Пробная запись"),
                                            ]),
                                            Node::Element(Tag::Svg, &[], &[
                                                Node::Element(Tag::Use, &[("href",Some("#i-wave"))], &[
                                                ]),
                                            ]),
                                        ]),
                                        Node::Element(Tag::Label, &[("class",Some("sr-only")),("for",Some("preview-text"))], &[
                                            Node::Text("Текст пробной записи"),
                                        ]),
                                        Node::Element(Tag::Textarea, &[("id",Some("preview-text")),("rows",Some("3")),("maxlength",Some("2000"))], &[
                                            Node::Text("У каждой истории есть голос. Давайте найдём ваш."),
                                        ]),
                                        Node::Element(Tag::Button, &[("class",Some("preview-button")),("id",Some("preview-button"))], &[
                                            Node::Element(Tag::Svg, &[], &[
                                                Node::Element(Tag::Use, &[("href",Some("#i-play"))], &[
                                                ]),
                                            ]),
                                            Node::Text("Прослушать голос"),
                                        ]),
                                        Node::Element(Tag::Div, &[("class",Some("audio-player")),("id",Some("audio-player")),("hidden",None)], &[
                                            Node::Element(Tag::Span, &[("id",Some("audio-label"))], &[
                                                Node::Text("Пробная запись"),
                                            ]),
                                            Node::Element(Tag::Audio, &[("id",Some("audio")),("controls",None),("preload",Some("none"))], &[
                                            ]),
                                        ]),
                                    ]),
                                    Node::Text("\n          "),
                                    Node::Element(Tag::Div, &[("class",Some("settings-section export-settings"))], &[
                                        Node::Element(Tag::Label, &[("for",Some("output-path"))], &[
                                            Node::Text("Папка результата"),
                                        ]),
                                        Node::Element(Tag::Input, &[("type",Some("text")),("id",Some("output-path")),("placeholder",Some("/home/you/VoiceMods/MyGame")),("autocomplete",Some("off")),("spellcheck",Some("false"))], &[
                                        ]),
                                        Node::Element(Tag::P, &[("class",Some("field-hint"))], &[
                                            Node::Text("Отдельная папка вне каталога игры. Готовые реплики сохраняются для повторного запуска."),
                                        ]),
                                        Node::Element(Tag::Details, &[("class",Some("advanced"))], &[
                                            Node::Element(Tag::Summary, &[], &[
                                                Node::Text("Дополнительные настройки"),
                                            ]),
                                            Node::Element(Tag::Label, &[("for",Some("worker-count"))], &[
                                                Node::Text("Параллельные задачи"),
                                            ]),
                                            Node::Element(Tag::Select, &[("id",Some("worker-count"))], &[
                                                Node::Element(Tag::Option, &[("value",Some("1"))], &[
                                                    Node::Text("1 · меньше памяти"),
                                                ]),
                                                Node::Element(Tag::Option, &[("value",Some("2")),("selected",None)], &[
                                                    Node::Text("2 · по умолчанию"),
                                                ]),
                                                Node::Element(Tag::Option, &[("value",Some("4"))], &[
                                                    Node::Text("4 · больше ресурсов"),
                                                ]),
                                            ]),
                                            Node::Element(Tag::Button, &[("class",Some("text-link")),("id",Some("scan-hardware"))], &[
                                                Node::Text("Проверить оборудование"),
                                            ]),
                                            Node::Element(Tag::P, &[("id",Some("hardware-result")),("class",Some("field-hint"))], &[
                                            ]),
                                        ]),
                                    ]),
                                    Node::Text("\n          "),
                                ]),
                                Node::Text("\n          "),
                                Node::Element(Tag::Fieldset, &[("class",Some("dubbing-settings"))], &[
                                    Node::Element(Tag::Legend, &[], &[
                                        Node::Text("Дубляж сцены"),
                                    ]),
                                    Node::Text("\n            "),
                                    Node::Element(Tag::Label, &[("for",Some("dub-direction"))], &[
                                        Node::Text("Язык перевода"),
                                    ]),
                                    Node::Element(Tag::Select, &[("id",Some("dub-direction"))], &[
                                        Node::Element(Tag::Option, &[("value",Some(""))], &[
                                            Node::Text("Озвучить исходный текст"),
                                        ]),
                                        Node::Element(Tag::Option, &[("value",Some("ru")),("selected",None)], &[
                                            Node::Text("Русский"),
                                        ]),
                                    ]),
                                    Node::Text("\n            "),
                                    Node::Element(Tag::Div, &[("id",Some("dub-options"))], &[
                                        Node::Element(Tag::Button, &[("id",Some("dub-connect")),("class",Some("button secondary")),("type",Some("button"))], &[
                                            Node::Text("Подключить модель или подписку"),
                                        ]),
                                        Node::Element(Tag::Label, &[("for",Some("dub-provider"))], &[
                                            Node::Text("Переводчик"),
                                        ]),
                                        Node::Element(Tag::Select, &[("id",Some("dub-provider"))], &[
                                            Node::Element(Tag::Option, &[("value",Some("")),("disabled",None)], &[
                                                Node::Text("Выберите переводчик"),
                                            ]),
                                            Node::Element(Tag::Option, &[("value",Some("ollama")),("selected",None)], &[
                                                Node::Text("Ollama · на устройстве"),
                                            ]),
                                            Node::Element(Tag::Option, &[("value",Some("opencode"))], &[
                                                Node::Text("OpenCode"),
                                            ]),
                                            Node::Element(Tag::Option, &[("value",Some("openrouter"))], &[
                                                Node::Text("OpenRouter"),
                                            ]),
                                            Node::Element(Tag::Option, &[("value",Some("openai"))], &[
                                                Node::Text("OpenAI"),
                                            ]),
                                            Node::Element(Tag::Option, &[("value",Some("anthropic"))], &[
                                                Node::Text("Anthropic"),
                                            ]),
                                            Node::Element(Tag::Option, &[("value",Some("groq"))], &[
                                                Node::Text("Groq"),
                                            ]),
                                            Node::Element(Tag::Option, &[("value",Some("mistral"))], &[
                                                Node::Text("Mistral AI"),
                                            ]),
                                            Node::Element(Tag::Option, &[("value",Some("deepseek"))], &[
                                                Node::Text("DeepSeek"),
                                            ]),
                                            Node::Element(Tag::Option, &[("value",Some("custom"))], &[
                                                Node::Text("Свой совместимый API"),
                                            ]),
                                        ]),
                                        Node::Text("\n            "),
                                        Node::Element(Tag::Label, &[("for",Some("dub-model"))], &[
                                            Node::Text("Модель перевода"),
                                        ]),
                                        Node::Element(Tag::Input, &[("id",Some("dub-model")),("placeholder",Some("ID модели у провайдера")),("maxlength",Some("200")),("list",Some("dub-model-list"))], &[
                                        ]),
                                        Node::Element(Tag::Datalist, &[("id",Some("dub-model-list"))], &[
                                        ]),
                                        Node::Element(Tag::P, &[("class",Some("field-hint"))], &[
                                            Node::Text("Выберите найденную модель или введите её ID. Облачные провайдеры используют API-ключ."),
                                        ]),
                                        Node::Text("\n            "),
                                        Node::Element(Tag::Div, &[("id",Some("dub-custom")),("hidden",None)], &[
                                            Node::Element(Tag::Label, &[("for",Some("dub-format"))], &[
                                                Node::Text("Формат API"),
                                            ]),
                                            Node::Element(Tag::Select, &[("id",Some("dub-format"))], &[
                                                Node::Element(Tag::Option, &[("value",Some("openai_chat"))], &[
                                                    Node::Text("OpenAI · Chat Completions"),
                                                ]),
                                                Node::Element(Tag::Option, &[("value",Some("openai_responses"))], &[
                                                    Node::Text("OpenAI · Responses"),
                                                ]),
                                                Node::Element(Tag::Option, &[("value",Some("anthropic"))], &[
                                                    Node::Text("Anthropic · Messages"),
                                                ]),
                                                Node::Element(Tag::Option, &[("value",Some("gemini"))], &[
                                                    Node::Text("Gemini · generateContent"),
                                                ]),
                                                Node::Element(Tag::Option, &[("value",Some("ollama"))], &[
                                                    Node::Text("Ollama · Chat"),
                                                ]),
                                            ]),
                                            Node::Element(Tag::Label, &[("for",Some("dub-endpoint"))], &[
                                                Node::Text("Базовый адрес API"),
                                            ]),
                                            Node::Element(Tag::Input, &[("id",Some("dub-endpoint")),("type",Some("url")),("placeholder",Some("https://…/v1"))], &[
                                            ]),
                                        ]),
                                        Node::Element(Tag::P, &[("class",Some("field-hint")),("id",Some("dub-opencode")),("hidden",None)], &[
                                            Node::Text("Модель в формате провайдер/модель. Вход выполняется через OpenCode."),
                                        ]),
                                        Node::Text("\n            "),
                                        Node::Element(Tag::Label, &[("id",Some("dub-auth")),("hidden",None)], &[
                                            Node::Text("Ключ API"),
                                            Node::Element(Tag::Input, &[("id",Some("dub-key")),("type",Some("password")),("autocomplete",Some("off")),("placeholder",Some("Только для текущего сеанса"))], &[
                                            ]),
                                        ]),
                                    ]),
                                    Node::Text("\n            "),
                                    Node::Element(Tag::Button, &[("type",Some("button")),("id",Some("dub-text")),("class",Some("button secondary")),("disabled",None)], &[
                                        Node::Text("Перевести текст"),
                                    ]),
                                    Node::Text("\n            "),
                                    Node::Element(Tag::P, &[("class",Some("field-hint")),("id",Some("dub-summary"))], &[
                                    ]),
                                    Node::Element(Tag::Button, &[("type",Some("button")),("id",Some("dub-trial")),("class",Some("button secondary")),("disabled",None)], &[
                                        Node::Text("Пробный дубляж · до 3 реплик"),
                                    ]),
                                    Node::Text("\n          "),
                                ]),
                            ]),
                            Node::Text("\n          "),
                            Node::Element(Tag::Div, &[("class",Some("generate-area"))], &[
                                Node::Element(Tag::Div, &[("class",Some("generate-meta"))], &[
                                    Node::Element(Tag::Span, &[("id",Some("generate-label"))], &[
                                        Node::Text("Откройте игру для начала"),
                                    ]),
                                    Node::Element(Tag::Button, &[("class",Some("text-link")),("id",Some("project-json-open")),("type",Some("button")),("aria-haspopup",Some("dialog"))], &[
                                        Node::Text("Настройки JSON"),
                                    ]),
                                ]),
                                Node::Element(Tag::Button, &[("class",Some("button primary")),("id",Some("generate-button")),("disabled",None)], &[
                                    Node::Element(Tag::Svg, &[], &[
                                        Node::Element(Tag::Use, &[("href",Some("#i-wave"))], &[
                                        ]),
                                    ]),
                                    Node::Element(Tag::Span, &[("id",Some("generate-button-text"))], &[
                                        Node::Text("Создать озвучку"),
                                    ]),
                                    Node::Element(Tag::Svg, &[], &[
                                        Node::Element(Tag::Use, &[("href",Some("#i-arrow"))], &[
                                        ]),
                                    ]),
                                ]),
                                Node::Element(Tag::Button, &[("class",Some("button secondary")),("id",Some("auto-selected")),("type",Some("button")),("hidden",None),("disabled",None)], &[
                                    Node::Text("Создать и подключить выбранный голос"),
                                ]),
                                Node::Element(Tag::Button, &[("class",Some("button secondary cancel-button")),("id",Some("cancel-button")),("hidden",None)], &[
                                    Node::Text("Остановить генерацию"),
                                ]),
                                Node::Element(Tag::Div, &[("class",Some("mini-progress")),("id",Some("mini-progress")),("hidden",None)], &[
                                    Node::Element(Tag::Progress, &[("id",Some("progress")),("value",Some("0")),("max",Some("1")),("aria-label",Some("Прогресс генерации"))], &[
                                    ]),
                                    Node::Element(Tag::Span, &[("id",Some("progress-label"))], &[
                                        Node::Text("Подготовка…"),
                                    ]),
                                ]),
                                Node::Element(Tag::Span, &[("class",Some("export-footnote"))], &[
                                    Node::Text("Аудио останется на вашем компьютере"),
                                ]),
                            ]),
                            Node::Text("\n        "),
                        ]),
                        Node::Text("\n      "),
                    ]),
                    Node::Text("\n      "),
                    Node::Element(Tag::Footer, &[("class",Some("main-footer"))], &[
                        Node::Element(Tag::Span, &[], &[
                            Node::Text("Сделано для ваших историй."),
                        ]),
                        Node::Element(Tag::Span, &[], &[
                            Node::Text("AnyGameVoice "),
                            Node::Element(Tag::Span, &[("class",Some("footer-separator"))], &[
                                Node::Text("/"),
                            ]),
                            Node::Text(" "),
                            Node::Element(Tag::Button, &[("class",Some("text-link license-link")),("id",Some("licenses-button")),("aria-haspopup",Some("dialog")),("aria-controls",Some("licenses-dialog"))], &[
                                Node::Text("Apache 2.0 · Лицензии"),
                            ]),
                        ]),
                    ]),
                    Node::Text("\n    "),
                ]),
                Node::Text("\n  "),
            ]),
            Node::Text("\n"),
        ]),
        Node::Text("\n\n"),
        Node::Element(Tag::Dialog, &[("id",Some("project-json-dialog")),("class",Some("material-dialog")),("aria-labelledby",Some("project-json-title"))], &[
            Node::Text("\n  "),
            Node::Element(Tag::Header, &[("class",Some("dialog-heading"))], &[
                Node::Element(Tag::Div, &[], &[
                    Node::Element(Tag::H2, &[("id",Some("project-json-title"))], &[
                        Node::Text("Настройки проекта · JSON"),
                    ]),
                    Node::Element(Tag::P, &[], &[
                        Node::Text("Измените настройки перед записью или скачайте файл для редактирования."),
                    ]),
                ]),
                Node::Element(Tag::Form, &[("method",Some("dialog"))], &[
                    Node::Element(Tag::Button, &[("class",Some("icon-button")),("aria-label",Some("Закрыть настройки JSON"))], &[
                        Node::Element(Tag::Svg, &[], &[
                            Node::Element(Tag::Use, &[("href",Some("#i-close"))], &[
                            ]),
                        ]),
                    ]),
                ]),
            ]),
            Node::Text("\n  "),
            Node::Element(Tag::Div, &[("class",Some("dialog-content"))], &[
                Node::Text("\n    "),
                Node::Element(Tag::Label, &[("for",Some("project-json-text"))], &[
                    Node::Text("JSON проекта"),
                ]),
                Node::Text("\n    "),
                Node::Element(Tag::Textarea, &[("id",Some("project-json-text")),("class",Some("project-json-editor")),("rows",Some("14")),("spellcheck",Some("false")),("autofocus",None)], &[
                ]),
                Node::Text("\n    "),
                Node::Element(Tag::P, &[("class",Some("field-hint"))], &[
                    Node::Text("Голоса из прежнего русского дубляжа указываются в "),
                    Node::Element(Tag::Code, &[], &[
                        Node::Text("protected_voices"),
                    ]),
                    Node::Text(". Для них "),
                    Node::Element(Tag::Code, &[], &[
                        Node::Text("strength"),
                    ]),
                    Node::Text(" задаёт силу переноса тембра XTTS от 0 до 1. По умолчанию используется 0.95. При значениях ниже 1 укажите "),
                    Node::Element(Tag::Code, &[], &[
                        Node::Text("base_voice"),
                    ]),
                    Node::Text(" — путь к WAV с другим голосом. При 1 используется только образец актёра. Сходство оценивается на слух."),
                ]),
                Node::Text("\n    "),
                Node::Element(Tag::P, &[("id",Some("project-json-error")),("class",Some("field-hint")),("role",Some("alert")),("hidden",None)], &[
                ]),
                Node::Text("\n  "),
            ]),
            Node::Text("\n  "),
            Node::Element(Tag::Footer, &[("class",Some("dialog-footer"))], &[
                Node::Element(Tag::Button, &[("class",Some("text-link")),("id",Some("project-json-download")),("type",Some("button"))], &[
                    Node::Text("Скачать JSON"),
                ]),
                Node::Element(Tag::Button, &[("class",Some("button primary")),("id",Some("project-json-apply")),("type",Some("button"))], &[
                    Node::Text("Применить"),
                ]),
            ]),
            Node::Text("\n"),
        ]),
        Node::Text("\n"),
        Node::Element(Tag::Dialog, &[("id",Some("setup-dialog")),("class",Some("material-dialog")),("aria-labelledby",Some("setup-title"))], &[
            Node::Text("\n"),
            Node::Element(Tag::Header, &[("class",Some("dialog-heading"))], &[
                Node::Element(Tag::Div, &[], &[
                    Node::Element(Tag::Span, &[("class",Some("dialog-eyebrow"))], &[
                        Node::Text("ПОДГОТОВКА ПРИЛОЖЕНИЯ"),
                    ]),
                    Node::Element(Tag::H2, &[("id",Some("setup-title"))], &[
                        Node::Text("Компоненты для озвучки"),
                    ]),
                    Node::Element(Tag::P, &[], &[
                        Node::Text("Покажем, что уже установлено и что потребуется скачать."),
                    ]),
                ]),
                Node::Element(Tag::Form, &[("method",Some("dialog"))], &[
                    Node::Element(Tag::Button, &[("class",Some("icon-button")),("aria-label",Some("Закрыть подготовку компонентов"))], &[
                        Node::Element(Tag::Svg, &[], &[
                            Node::Element(Tag::Use, &[("href",Some("#i-close"))], &[
                            ]),
                        ]),
                    ]),
                ]),
            ]),
            Node::Text("\n"),
            Node::Element(Tag::Div, &[("class",Some("dialog-content"))], &[
                Node::Element(Tag::Label, &[("for",Some("setup-language"))], &[
                    Node::Text("Язык голоса"),
                ]),
                Node::Element(Tag::Select, &[("id",Some("setup-language"))], &[
                    Node::Element(Tag::Option, &[("value",Some("ru"))], &[
                        Node::Text("Русский"),
                    ]),
                    Node::Element(Tag::Option, &[("value",Some("en"))], &[
                        Node::Text("English"),
                    ]),
                ]),
                Node::Element(Tag::Div, &[("id",Some("setup-list")),("class",Some("setup-list"))], &[
                ]),
                Node::Element(Tag::P, &[("id",Some("setup-summary")),("class",Some("field-hint"))], &[
                ]),
                Node::Element(Tag::P, &[("id",Some("setup-notice")),("class",Some("field-hint"))], &[
                    Node::Text("Загрузка начнётся после нажатия кнопки. Компоненты хранятся отдельно от системного Python. Для первоначальной подготовки нужно не менее 2 ГБ свободного места."),
                ]),
                Node::Element(Tag::Progress, &[("id",Some("setup-progress")),("aria-label",Some("Текущая загрузка компонентов")),("hidden",None)], &[
                ]),
                Node::Element(Tag::P, &[("id",Some("setup-status")),("role",Some("status")),("aria-live",Some("polite"))], &[
                ]),
            ]),
            Node::Text("\n"),
            Node::Element(Tag::Footer, &[("class",Some("dialog-footer"))], &[
                Node::Element(Tag::Button, &[("class",Some("text-link")),("id",Some("setup-manual")),("type",Some("button"))], &[
                    Node::Text("Указать SDK вручную"),
                ]),
                Node::Element(Tag::Button, &[("class",Some("text-link")),("id",Some("setup-cancel")),("type",Some("button")),("hidden",None)], &[
                    Node::Text("Остановить подготовку"),
                ]),
                Node::Element(Tag::Button, &[("class",Some("button primary")),("id",Some("setup-install")),("type",Some("button")),("disabled",None)], &[
                    Node::Text("Установить компоненты"),
                ]),
            ]),
            Node::Text("\n"),
        ]),
        Node::Text("\n"),
        Node::Element(Tag::Dialog, &[("id",Some("help-dialog")),("class",Some("material-dialog help-dialog")),("aria-labelledby",Some("help-title"))], &[
            Node::Text("\n  "),
            Node::Element(Tag::Header, &[("class",Some("dialog-heading"))], &[
                Node::Element(Tag::Div, &[], &[
                    Node::Element(Tag::Span, &[("class",Some("dialog-eyebrow"))], &[
                        Node::Text("НАЧНИТЕ ЗДЕСЬ"),
                    ]),
                    Node::Element(Tag::H2, &[("id",Some("help-title"))], &[
                        Node::Text("Как пользоваться AnyGameVoice"),
                    ]),
                    Node::Element(Tag::P, &[], &[
                        Node::Text("Для начала достаточно выбрать установленную игру."),
                    ]),
                ]),
                Node::Element(Tag::Form, &[("method",Some("dialog"))], &[
                    Node::Element(Tag::Button, &[("class",Some("icon-button")),("aria-label",Some("Закрыть инструкцию")),("autofocus",None)], &[
                        Node::Element(Tag::Svg, &[], &[
                            Node::Element(Tag::Use, &[("href",Some("#i-close"))], &[
                            ]),
                        ]),
                    ]),
                ]),
            ]),
            Node::Text("\n  "),
            Node::Element(Tag::Div, &[("class",Some("dialog-content help-content"))], &[
                Node::Text("\n    "),
                Node::Element(Tag::Ol, &[("class",Some("help-steps"))], &[
                    Node::Element(Tag::Li, &[], &[
                        Node::Element(Tag::Strong, &[], &[
                            Node::Text("Выберите игру"),
                        ]),
                        Node::Element(Tag::P, &[], &[
                            Node::Text("Приложение найдёт доступные библиотеки Steam и стандартную папку игр. Нажмите «Выбрать из библиотеки» и выберите название. Или нажмите «Указать папку» и откройте каталог, где лежит файл запуска игры — например, "),
                            Node::Element(Tag::Code, &[], &[
                                Node::Text("SteamLibrary/steamapps/common/Название игры"),
                            ]),
                            Node::Text("."),
                        ]),
                        Node::Element(Tag::P, &[], &[
                            Node::Text("Выбирайте саму игру, а не сохранения, рабочий стол или всю библиотеку. Если внутри несколько игр, приложение предложит выбрать одну."),
                        ]),
                    ]),
                    Node::Text("\n    "),
                    Node::Element(Tag::Li, &[], &[
                        Node::Element(Tag::Strong, &[], &[
                            Node::Text("Выберите переводчик"),
                        ]),
                        Node::Element(Tag::P, &[], &[
                            Node::Text("В панели «Озвучка» выберите язык перевода, провайдера и модель. «Перевести текст» сохранит реплики на выбранном языке, даже если для него ещё нет голоса. Ollama работает на компьютере. Для облачного запроса студия попросит подтверждение. Автоматический режим подберёт установленный голос для русского текста."),
                        ]),
                        Node::Element(Tag::P, &[], &[
                            Node::Text("Если нужен исходный язык, выберите «Озвучить исходный текст»."),
                        ]),
                    ]),
                    Node::Text("\n    "),
                    Node::Element(Tag::Li, &[], &[
                        Node::Element(Tag::Strong, &[], &[
                            Node::Text("Послушайте до трёх реплик"),
                        ]),
                        Node::Element(Tag::P, &[], &[
                            Node::Text("Нажмите «Пробный дубляж». В разделе «Генерация» сравните оригинал с переводом и послушайте голос. Если результат подходит, нажмите «Создать автоматически». Полный дубляж использует готовые записи с теми же настройками."),
                        ]),
                    ]),
                    Node::Text("\n    "),
                    Node::Element(Tag::Li, &[], &[
                        Node::Element(Tag::Strong, &[], &[
                            Node::Text("Слушайте или запускайте игру"),
                        ]),
                        Node::Element(Tag::P, &[], &[
                            Node::Text("Кнопка «Открыть папку результата» покажет WAV-файлы и отчёт. Реплики можно прослушать в студии."),
                        ]),
                        Node::Element(Tag::P, &[], &[
                            Node::Text("В Ren’Py и Lost Coast мод устанавливается и проверяется автоматически: перезапустите игру. «Отключить озвучку» возвращает исходный звук после перезапуска игры. Голос, синхронизацию губ и поведение сцен нужно проверить в самой игре."),
                        ]),
                    ]),
                ]),
                Node::Text("\n    "),
                Node::Element(Tag::H3, &[], &[
                    Node::Text("Что поддерживается сейчас"),
                ]),
                Node::Element(Tag::P, &[], &[
                    Node::Element(Tag::Strong, &[], &[
                        Node::Text("Lost Coast:"),
                    ]),
                    Node::Text(" русские субтитры → новый голос Рыбака → мод в "),
                    Node::Element(Tag::Code, &[], &[
                        Node::Text("lostcoast/custom"),
                    ]),
                    Node::Text(". Кашель, шумы и реплики без надёжной связи со звуком сохраняются. Комментарии разработчиков не переозвучиваются. Оригинальные архивы не изменяются."),
                ]),
                Node::Element(Tag::P, &[], &[
                    Node::Element(Tag::Strong, &[], &[
                        Node::Text("Ren’Py (.rpy):"),
                    ]),
                    Node::Text(" автоматическая установка и проверка мода по идентификаторам движка. Нужен Ren’Py SDK; установленный SDK определяется автоматически или выбирается через «Настроить вручную». Сценарий должен поддерживаться полностью. "),
                    Node::Element(Tag::Strong, &[], &[
                        Node::Text("RPG Maker (Map JSON), Godot Dialogue Manager (.dialogue):"),
                    ]),
                    Node::Text(" автоматическое создание аудиофайлов. Подключение их в игру пока выполняется отдельно. Для Unity, Unreal, .rpa и .rpyc нужен соответствующий адаптер; приложение сообщит об этом до записи."),
                ]),
                Node::Text("\n    "),
                Node::Element(Tag::Details, &[], &[
                    Node::Element(Tag::Summary, &[], &[
                        Node::Text("Если голос или компонент не найден"),
                    ]),
                    Node::Element(Tag::P, &[], &[
                        Node::Text("Нажмите «Подготовить приложение» в панели автоматического режима. Доступны русский и английский голоса, Piper, SDK Ren’Py (Linux x86-64/ARM64) и FFmpeg для Lost Coast. Приложение покажет размер, источник и лицензию, установит компоненты отдельно от системы и выполнит пробную запись. После подготовки прерванный автоматический запуск продолжится. Для других голосов укажите пару "),
                        Node::Element(Tag::Code, &[], &[
                            Node::Text("имя.onnx"),
                        ]),
                        Node::Text(" и "),
                        Node::Element(Tag::Code, &[], &[
                            Node::Text("имя.onnx.json"),
                        ]),
                        Node::Text(" через «Настроить вручную» → «Основной голос»."),
                    ]),
                ]),
                Node::Text("\n    "),
                Node::Element(Tag::Details, &[], &[
                    Node::Element(Tag::Summary, &[], &[
                        Node::Text("Если папка не подходит"),
                    ]),
                    Node::Element(Tag::P, &[], &[
                        Node::Text("В Steam откройте игру → «Управление» → «Просмотреть локальные файлы». Эту папку нужно выбрать в AnyGameVoice. Для Lost Coast подходит также папка Half-Life 2: приложение найдёт lostcoast внутри. Для SDK выберите каталог с файлом renpy.sh."),
                    ]),
                ]),
                Node::Text("\n    "),
                Node::Element(Tag::Details, &[], &[
                    Node::Element(Tag::Summary, &[], &[
                        Node::Text("Если нужны разные голоса"),
                    ]),
                    Node::Element(Tag::P, &[], &[
                        Node::Text("Выключите «Автоматически» до выбора игры. Откройте «Настроить вручную», выберите язык и основной голос, затем назначьте другие голоса в разделе «Персонажи». Для Ren’Py и Lost Coast нажмите «Создать и подключить выбранный голос» — приложение проверит и установит мод с вашими голосами. Кнопка «Создать озвучку» сохраняет только аудиофайлы."),
                    ]),
                ]),
                Node::Text("\n  "),
            ]),
            Node::Element(Tag::Footer, &[("class",Some("dialog-footer"))], &[
                Node::Element(Tag::Button, &[("class",Some("text-link")),("id",Some("help-demo"))], &[
                    Node::Text("Проверить на учебной сцене"),
                ]),
                Node::Element(Tag::Button, &[("class",Some("button primary")),("id",Some("help-choose"))], &[
                    Node::Text("Выбрать игру"),
                ]),
            ]),
            Node::Text("\n"),
        ]),
        Node::Text("\n"),
        Node::Element(Tag::Dialog, &[("id",Some("steam-picker")),("class",Some("material-dialog")),("aria-labelledby",Some("steam-title"))], &[
            Node::Element(Tag::Header, &[("class",Some("dialog-heading"))], &[
                Node::Element(Tag::Div, &[], &[
                    Node::Element(Tag::Span, &[("class",Some("dialog-eyebrow"))], &[
                        Node::Text("УСТАНОВЛЕНО НА ЭТОМ ПК"),
                    ]),
                    Node::Element(Tag::H2, &[("id",Some("steam-title"))], &[
                        Node::Text("Найденные игры"),
                    ]),
                ]),
                Node::Element(Tag::Form, &[("method",Some("dialog"))], &[
                    Node::Element(Tag::Button, &[("class",Some("icon-button")),("aria-label",Some("Закрыть список игр"))], &[
                        Node::Element(Tag::Svg, &[], &[
                            Node::Element(Tag::Use, &[("href",Some("#i-close"))], &[
                            ]),
                        ]),
                    ]),
                ]),
            ]),
            Node::Element(Tag::Div, &[("class",Some("dialog-content"))], &[
                Node::Element(Tag::Label, &[("class",Some("sr-only")),("for",Some("steam-filter"))], &[
                    Node::Text("Найти игру"),
                ]),
                Node::Element(Tag::Input, &[("id",Some("steam-filter")),("placeholder",Some("Найти игру по названию…")),("type",Some("search"))], &[
                ]),
                Node::Element(Tag::P, &[("id",Some("game-libraries")),("class",Some("field-hint"))], &[
                ]),
                Node::Element(Tag::Div, &[("id",Some("steam-list")),("class",Some("steam-list")),("aria-live",Some("polite"))], &[
                ]),
            ]),
            Node::Element(Tag::Footer, &[("class",Some("dialog-footer"))], &[
                Node::Element(Tag::Span, &[], &[
                    Node::Text("Выбор игры запускает автоматическую подготовку."),
                ]),
                Node::Element(Tag::Form, &[("method",Some("dialog"))], &[
                    Node::Element(Tag::Button, &[("class",Some("text-link"))], &[
                        Node::Text("Отмена"),
                    ]),
                ]),
            ]),
        ]),
        Node::Text("\n"),
        Node::Element(Tag::Dialog, &[("id",Some("welcome-dialog")),("class",Some("material-dialog welcome-dialog")),("aria-labelledby",Some("welcome-title")),("aria-describedby",Some("welcome-description"))], &[
            Node::Text("\n  "),
            Node::Element(Tag::Header, &[("class",Some("dialog-heading"))], &[
                Node::Text("\n    "),
                Node::Element(Tag::Div, &[], &[
                    Node::Element(Tag::H2, &[("id",Some("welcome-title")),("tabindex",Some("-1"))], &[
                        Node::Text("Добро пожаловать в AnyGameVoice"),
                    ]),
                    Node::Element(Tag::P, &[("id",Some("welcome-description"))], &[
                        Node::Text("Где будут работать ваши модели?"),
                    ]),
                ]),
                Node::Text("\n    "),
                Node::Element(Tag::Form, &[("method",Some("dialog"))], &[
                    Node::Element(Tag::Button, &[("class",Some("icon-button")),("aria-label",Some("Закрыть приветственное окно"))], &[
                        Node::Element(Tag::Svg, &[], &[
                            Node::Element(Tag::Use, &[("href",Some("#i-close"))], &[
                            ]),
                        ]),
                    ]),
                ]),
                Node::Text("\n  "),
            ]),
            Node::Text("\n  "),
            Node::Element(Tag::Div, &[("class",Some("dialog-content"))], &[
                Node::Text("\n    "),
                Node::Element(Tag::Div, &[("id",Some("welcome-mode-panel")),("class",Some("welcome-mode-grid"))], &[
                    Node::Text("\n      "),
                    Node::Element(Tag::Button, &[("class",Some("welcome-mode-card")),("data-welcome-mode",Some("cloud")),("type",Some("button")),("autofocus",None)], &[
                        Node::Text("\n        "),
                        Node::Element(Tag::Svg, &[("aria-hidden",Some("true"))], &[
                            Node::Element(Tag::Use, &[("href",Some("#i-cloud"))], &[
                            ]),
                        ]),
                        Node::Text("\n        "),
                        Node::Element(Tag::Strong, &[], &[
                            Node::Text("Облачное"),
                        ]),
                        Node::Element(Tag::Span, &[], &[
                            Node::Text("LLM на внешнем сервисе"),
                        ]),
                        Node::Text("\n      "),
                    ]),
                    Node::Text("\n      "),
                    Node::Element(Tag::Button, &[("class",Some("welcome-mode-card")),("data-welcome-mode",Some("local")),("type",Some("button"))], &[
                        Node::Text("\n        "),
                        Node::Element(Tag::Svg, &[("aria-hidden",Some("true"))], &[
                            Node::Element(Tag::Use, &[("href",Some("#i-tower"))], &[
                            ]),
                        ]),
                        Node::Text("\n        "),
                        Node::Element(Tag::Strong, &[], &[
                            Node::Text("Локальное"),
                        ]),
                        Node::Element(Tag::Span, &[], &[
                            Node::Text("Модели на вашем компьютере"),
                        ]),
                        Node::Text("\n      "),
                    ]),
                    Node::Text("\n    "),
                ]),
                Node::Text("\n    "),
                Node::Element(Tag::Details, &[("id",Some("welcome-comparison")),("class",Some("welcome-comparison")),("open",None),("hidden",None)], &[
                    Node::Text("\n      "),
                    Node::Element(Tag::Summary, &[], &[
                        Node::Text("Сравнение LLM для русских реплик"),
                    ]),
                    Node::Text("\n      "),
                    Node::Element(Tag::P, &[("id",Some("welcome-ranking-status")),("class",Some("field-hint")),("role",Some("status"))], &[
                    ]),
                    Node::Text("\n      "),
                    Node::Element(Tag::Ul, &[("id",Some("welcome-ranking-models"))], &[
                    ]),
                    Node::Text("\n      "),
                    Node::Element(Tag::P, &[("class",Some("field-hint"))], &[
                        Node::Text("Сравнение по первым 100 позициям Arena для русского текста. Цены OpenRouter за 1 млн токенов указаны для ввода и вывода по порядку."),
                    ]),
                    Node::Text("\n      "),
                    Node::Element(Tag::A, &[("class",Some("text-link")),("href",Some("https://arena.ai/leaderboard/chat/text/russian")),("target",Some("_blank")),("rel",Some("noopener noreferrer"))], &[
                        Node::Text("Открыть рейтинг Arena"),
                    ]),
                    Node::Text("\n    "),
                ]),
                Node::Text("\n    "),
                Node::Element(Tag::Div, &[("id",Some("welcome-provider-panel")),("hidden",None)], &[
                    Node::Text("\n      "),
                    Node::Element(Tag::Fieldset, &[("class",Some("welcome-providers"))], &[
                        Node::Text("\n        "),
                        Node::Element(Tag::Legend, &[("class",Some("sr-only"))], &[
                            Node::Text("Провайдер"),
                        ]),
                        Node::Text("\n        "),
                        Node::Element(Tag::H3, &[("class",Some("welcome-provider-heading"))], &[
                            Node::Text("Клиенты на этом компьютере"),
                        ]),
                        Node::Text("\n        "),
                        Node::Element(Tag::Div, &[("id",Some("welcome-client-list")),("class",Some("welcome-client-list"))], &[
                        ]),
                        Node::Text("\n        "),
                        Node::Element(Tag::Div, &[("id",Some("welcome-detected")),("hidden",None)], &[
                            Node::Text("\n          "),
                            Node::Element(Tag::P, &[], &[
                                Node::Text("Также найдены"),
                            ]),
                            Node::Text("\n          "),
                            Node::Element(Tag::Ul, &[("id",Some("welcome-detected-list")),("aria-label",Some("Другие установленные агенты"))], &[
                            ]),
                            Node::Text("\n          "),
                            Node::Element(Tag::P, &[("class",Some("field-hint"))], &[
                                Node::Text("Для этих клиентов тариф и лимиты пока не подтверждены."),
                            ]),
                            Node::Text("\n        "),
                        ]),
                        Node::Text("\n        "),
                        Node::Element(Tag::H3, &[("class",Some("welcome-provider-heading"))], &[
                            Node::Text("Облачные сервисы "),
                            Node::Element(Tag::Span, &[("id",Some("welcome-provider-count"))], &[
                            ]),
                        ]),
                        Node::Text("\n        "),
                        Node::Element(Tag::Label, &[("class",Some("sr-only")),("for",Some("welcome-provider-search"))], &[
                            Node::Text("Поиск провайдера"),
                        ]),
                        Node::Text("\n        "),
                        Node::Element(Tag::Input, &[("id",Some("welcome-provider-search")),("type",Some("search")),("placeholder",Some("Найти OpenAI, Anthropic, Copilot…")),("autocomplete",Some("off"))], &[
                        ]),
                        Node::Text("\n        "),
                        Node::Element(Tag::Div, &[("class",Some("welcome-filter"))], &[
                            Node::Element(Tag::Label, &[], &[
                                Node::Element(Tag::Input, &[("type",Some("checkbox")),("id",Some("welcome-providers-connected"))], &[
                                ]),
                                Node::Text(" Только подключённые"),
                            ]),
                            Node::Element(Tag::Label, &[], &[
                                Node::Element(Tag::Input, &[("type",Some("checkbox")),("id",Some("welcome-providers-free"))], &[
                                ]),
                                Node::Text(" С бесплатными моделями"),
                            ]),
                        ]),
                        Node::Text("\n        "),
                        Node::Element(Tag::Div, &[("id",Some("welcome-provider-list")),("class",Some("welcome-provider-list")),("role",Some("region")),("aria-label",Some("Каталог облачных сервисов")),("tabindex",Some("0"))], &[
                        ]),
                        Node::Text("\n        "),
                        Node::Element(Tag::Div, &[("id",Some("welcome-custom-provider"))], &[
                        ]),
                        Node::Text("\n      "),
                    ]),
                    Node::Text("\n      "),
                    Node::Element(Tag::P, &[("id",Some("welcome-provider-detail")),("class",Some("field-hint")),("hidden",None)], &[
                    ]),
                    Node::Text("\n      "),
                    Node::Element(Tag::P, &[("id",Some("welcome-provider-status")),("class",Some("field-hint")),("role",Some("status"))], &[
                    ]),
                    Node::Text("\n      "),
                    Node::Element(Tag::Button, &[("id",Some("welcome-provider-login")),("class",Some("button secondary")),("type",Some("button")),("hidden",None)], &[
                        Node::Text("Подключить через OpenCode"),
                    ]),
                    Node::Text("\n      "),
                    Node::Element(Tag::Button, &[("id",Some("welcome-provider-refresh")),("class",Some("text-link")),("type",Some("button"))], &[
                        Node::Text("Обновить статусы"),
                    ]),
                    Node::Text("\n      "),
                    Node::Element(Tag::A, &[("id",Some("welcome-provider-site")),("class",Some("text-link")),("target",Some("_blank")),("rel",Some("noopener noreferrer")),("hidden",None)], &[
                        Node::Text("Открыть сайт провайдера"),
                    ]),
                    Node::Text("\n      "),
                    Node::Element(Tag::Div, &[("id",Some("welcome-openrouter-fields")),("class",Some("welcome-custom-fields")),("hidden",None)], &[
                        Node::Text("\n        "),
                        Node::Element(Tag::Label, &[("for",Some("welcome-openrouter-key"))], &[
                            Node::Text("API-ключ OpenRouter"),
                        ]),
                        Node::Text("\n        "),
                        Node::Element(Tag::Input, &[("id",Some("welcome-openrouter-key")),("type",Some("password")),("maxlength",Some("4096")),("autocomplete",Some("off")),("spellcheck",Some("false"))], &[
                        ]),
                        Node::Text("\n        "),
                        Node::Element(Tag::P, &[("class",Some("field-hint"))], &[
                            Node::Text("Можно посмотреть каталог без ключа. Если укажете ключ, студия проверит его и запомнит до перезагрузки этой вкладки."),
                        ]),
                        Node::Text("\n      "),
                    ]),
                    Node::Text("\n      "),
                    Node::Element(Tag::Div, &[("id",Some("welcome-custom-fields")),("class",Some("welcome-custom-fields")),("hidden",None)], &[
                        Node::Text("\n        "),
                        Node::Element(Tag::Label, &[("for",Some("welcome-custom-name"))], &[
                            Node::Text("Название"),
                        ]),
                        Node::Text("\n        "),
                        Node::Element(Tag::Input, &[("id",Some("welcome-custom-name")),("maxlength",Some("80")),("placeholder",Some("Свой провайдер"))], &[
                        ]),
                        Node::Text("\n        "),
                        Node::Element(Tag::Label, &[("for",Some("welcome-custom-format"))], &[
                            Node::Text("Формат API"),
                        ]),
                        Node::Text("\n        "),
                        Node::Element(Tag::Select, &[("id",Some("welcome-custom-format"))], &[
                            Node::Element(Tag::Option, &[("value",Some("openai_chat"))], &[
                                Node::Text("OpenAI · Chat Completions"),
                            ]),
                            Node::Element(Tag::Option, &[("value",Some("openai_responses"))], &[
                                Node::Text("OpenAI · Responses"),
                            ]),
                            Node::Element(Tag::Option, &[("value",Some("anthropic"))], &[
                                Node::Text("Anthropic · Messages"),
                            ]),
                            Node::Element(Tag::Option, &[("value",Some("gemini"))], &[
                                Node::Text("Gemini · generateContent"),
                            ]),
                            Node::Element(Tag::Option, &[("value",Some("ollama"))], &[
                                Node::Text("Ollama · Chat"),
                            ]),
                        ]),
                        Node::Text("\n        "),
                        Node::Element(Tag::Label, &[("for",Some("welcome-custom-url"))], &[
                            Node::Text("Базовый URL API"),
                        ]),
                        Node::Text("\n        "),
                        Node::Element(Tag::Input, &[("id",Some("welcome-custom-url")),("type",Some("url")),("maxlength",Some("2048")),("placeholder",Some("https://example.com/v1")),("autocomplete",Some("off"))], &[
                        ]),
                        Node::Text("\n        "),
                        Node::Element(Tag::Label, &[("for",Some("welcome-custom-key"))], &[
                            Node::Text("API-ключ (если нужен)"),
                        ]),
                        Node::Text("\n        "),
                        Node::Element(Tag::Input, &[("id",Some("welcome-custom-key")),("type",Some("password")),("maxlength",Some("4096")),("autocomplete",Some("off")),("spellcheck",Some("false"))], &[
                        ]),
                        Node::Text("\n        "),
                        Node::Element(Tag::P, &[("class",Some("field-hint"))], &[
                            Node::Text("Для OpenAI Chat можно загрузить каталог. Для других форматов укажите ID модели вручную. Ключ хранится только в этой вкладке."),
                        ]),
                        Node::Text("\n        "),
                        Node::Element(Tag::Button, &[("id",Some("welcome-custom-manual")),("class",Some("text-link")),("type",Some("button"))], &[
                            Node::Text("Ввести ID модели вручную"),
                        ]),
                        Node::Text("\n      "),
                    ]),
                    Node::Text("\n    "),
                ]),
                Node::Text("\n    "),
                Node::Element(Tag::Div, &[("id",Some("welcome-llm-panel")),("hidden",None)], &[
                    Node::Text("\n      "),
                    Node::Element(Tag::Div, &[("id",Some("welcome-model-search-field")),("hidden",None)], &[
                        Node::Element(Tag::Label, &[("for",Some("welcome-model-search"))], &[
                            Node::Text("Поиск модели"),
                        ]),
                        Node::Element(Tag::Input, &[("id",Some("welcome-model-search")),("type",Some("search")),("placeholder",Some("Название или ID")),("autocomplete",Some("off"))], &[
                        ]),
                    ]),
                    Node::Text("\n      "),
                    Node::Element(Tag::Label, &[("id",Some("welcome-research-label")),("for",Some("welcome-research"))], &[
                        Node::Text("Модель для исследования"),
                    ]),
                    Node::Text("\n      "),
                    Node::Element(Tag::Select, &[("id",Some("welcome-research")),("aria-describedby",Some("welcome-research-note"))], &[
                    ]),
                    Node::Text("\n      "),
                    Node::Element(Tag::Div, &[("id",Some("welcome-local-models")),("hidden",None)], &[
                        Node::Text("\n        "),
                        Node::Element(Tag::P, &[("id",Some("welcome-local-status")),("class",Some("field-hint")),("role",Some("status"))], &[
                        ]),
                        Node::Text("\n        "),
                        Node::Element(Tag::Section, &[("id",Some("welcome-local-recommendation")),("class",Some("local-recommendation")),("aria-live",Some("polite"))], &[
                        ]),
                        Node::Text("\n        "),
                        Node::Element(Tag::Details, &[("class",Some("local-ratings"))], &[
                            Node::Text("\n          "),
                            Node::Element(Tag::Summary, &[], &[
                                Node::Text("Сравнение моделей · LLM Stats"),
                            ]),
                            Node::Text("\n          "),
                            Node::Element(Tag::P, &[("id",Some("local-ratings-status")),("class",Some("field-hint")),("role",Some("status"))], &[
                                Node::Text("Проверяем доступность статистики…"),
                            ]),
                            Node::Text("\n          "),
                            Node::Element(Tag::Label, &[("for",Some("local-ratings-key"))], &[
                                Node::Text("API-ключ LLM Stats"),
                            ]),
                            Node::Text("\n          "),
                            Node::Element(Tag::Input, &[("id",Some("local-ratings-key")),("type",Some("password")),("maxlength",Some("4096")),("autocomplete",Some("off")),("spellcheck",Some("false"))], &[
                            ]),
                            Node::Text("\n          "),
                            Node::Element(Tag::Button, &[("id",Some("local-ratings-connect")),("type",Some("button")),("class",Some("text-link"))], &[
                                Node::Text("Загрузить оценки"),
                            ]),
                            Node::Text("\n          "),
                            Node::Element(Tag::P, &[("class",Some("field-hint"))], &[
                                Node::Text("Ключ используется для запроса и не сохраняется. IFBench проверяет следование инструкциям."),
                            ]),
                            Node::Text("\n          "),
                            Node::Element(Tag::A, &[("class",Some("text-link")),("href",Some("https://llm-stats.com/developer")),("target",Some("_blank")),("rel",Some("noopener noreferrer"))], &[
                                Node::Text("Получить ключ LLM Stats"),
                            ]),
                            Node::Text("\n        "),
                        ]),
                        Node::Text("\n        "),
                        Node::Element(Tag::Label, &[("class",Some("sr-only")),("for",Some("welcome-local-search"))], &[
                            Node::Text("Найти локальную модель"),
                        ]),
                        Node::Text("\n        "),
                        Node::Element(Tag::Input, &[("id",Some("welcome-local-search")),("type",Some("search")),("placeholder",Some("Найти модель")),("autocomplete",Some("off"))], &[
                        ]),
                        Node::Text("\n        "),
                        Node::Element(Tag::Div, &[("id",Some("welcome-local-list")),("class",Some("local-model-list"))], &[
                        ]),
                        Node::Text("\n      "),
                    ]),
                    Node::Text("\n      "),
                    Node::Element(Tag::Div, &[("id",Some("welcome-custom-model-field")),("hidden",None)], &[
                        Node::Text("\n        "),
                        Node::Element(Tag::Label, &[("for",Some("welcome-custom-model"))], &[
                            Node::Text("ID модели вручную"),
                        ]),
                        Node::Text("\n        "),
                        Node::Element(Tag::Input, &[("id",Some("welcome-custom-model")),("maxlength",Some("200")),("autocomplete",Some("off")),("spellcheck",Some("false")),("placeholder",Some("имя модели у провайдера"))], &[
                        ]),
                        Node::Text("\n      "),
                    ]),
                    Node::Text("\n      "),
                    Node::Element(Tag::P, &[("id",Some("welcome-research-note")),("class",Some("field-hint")),("role",Some("status"))], &[
                    ]),
                    Node::Text("\n      "),
                    Node::Element(Tag::A, &[("id",Some("welcome-cloud-card")),("class",Some("text-link")),("target",Some("_blank")),("rel",Some("noopener noreferrer")),("hidden",None)], &[
                        Node::Text("Карточка и цены на OpenRouter"),
                    ]),
                    Node::Text("\n      "),
                    Node::Element(Tag::Button, &[("id",Some("welcome-refresh")),("class",Some("text-link")),("type",Some("button")),("hidden",None)], &[
                        Node::Text("Повторить проверку"),
                    ]),
                    Node::Text("\n    "),
                ]),
                Node::Text("\n    "),
                Node::Element(Tag::Div, &[("id",Some("welcome-voice-panel")),("hidden",None)], &[
                    Node::Text("\n      "),
                    Node::Element(Tag::Label, &[("for",Some("welcome-voice"))], &[
                        Node::Text("Модель озвучки"),
                    ]),
                    Node::Text("\n      "),
                    Node::Element(Tag::Select, &[("id",Some("welcome-voice")),("aria-describedby",Some("welcome-voice-note"))], &[
                    ]),
                    Node::Text("\n      "),
                    Node::Element(Tag::P, &[("id",Some("welcome-voice-note")),("class",Some("field-hint")),("role",Some("status"))], &[
                    ]),
                    Node::Text("\n      "),
                    Node::Element(Tag::Button, &[("id",Some("welcome-install")),("class",Some("text-link")),("type",Some("button")),("hidden",None)], &[
                        Node::Text("Подготовить Piper и голос"),
                    ]),
                    Node::Text("\n    "),
                ]),
                Node::Text("\n  "),
            ]),
            Node::Text("\n  "),
            Node::Element(Tag::Footer, &[("class",Some("dialog-footer welcome-footer"))], &[
                Node::Text("\n    "),
                Node::Element(Tag::Form, &[("method",Some("dialog")),("id",Some("welcome-later"))], &[
                    Node::Element(Tag::Button, &[("class",Some("text-link"))], &[
                        Node::Text("Позже"),
                    ]),
                ]),
                Node::Text("\n    "),
                Node::Element(Tag::Button, &[("id",Some("welcome-back")),("class",Some("text-link")),("type",Some("button")),("hidden",None)], &[
                    Node::Text("Назад"),
                ]),
                Node::Text("\n    "),
                Node::Element(Tag::Button, &[("id",Some("welcome-catalog")),("class",Some("text-link")),("type",Some("button")),("disabled",None)], &[
                    Node::Text("Сравнить все модели"),
                ]),
                Node::Text("\n    "),
                Node::Element(Tag::Button, &[("id",Some("welcome-continue")),("class",Some("button primary")),("type",Some("button")),("hidden",None)], &[
                    Node::Text("Продолжить"),
                ]),
                Node::Text("\n  "),
            ]),
            Node::Text("\n"),
        ]),
        Node::Text("\n"),
        Node::Element(Tag::Dialog, &[("id",Some("model-picker")),("class",Some("material-dialog model-picker")),("aria-labelledby",Some("model-picker-title"))], &[
            Node::Text("\n  "),
            Node::Element(Tag::Header, &[("class",Some("dialog-heading"))], &[
                Node::Element(Tag::Div, &[], &[
                    Node::Element(Tag::Span, &[("class",Some("dialog-eyebrow"))], &[
                        Node::Text("ПОДБОР ПО РЕСУРСАМ"),
                    ]),
                    Node::Element(Tag::H2, &[("id",Some("model-picker-title"))], &[
                        Node::Text("Выберите модели"),
                    ]),
                    Node::Element(Tag::P, &[], &[
                        Node::Text("Доступность, оценка памяти и назначение показаны отдельно."),
                    ]),
                ]),
                Node::Element(Tag::Form, &[("method",Some("dialog"))], &[
                    Node::Element(Tag::Button, &[("class",Some("icon-button")),("aria-label",Some("Закрыть выбор моделей")),("autofocus",None)], &[
                        Node::Element(Tag::Svg, &[], &[
                            Node::Element(Tag::Use, &[("href",Some("#i-close"))], &[
                            ]),
                        ]),
                    ]),
                ]),
            ]),
            Node::Text("\n  "),
            Node::Element(Tag::Div, &[("class",Some("dialog-content"))], &[
                Node::Element(Tag::Fieldset, &[("class",Some("model-fieldset"))], &[
                    Node::Element(Tag::Legend, &[], &[
                        Node::Text("Синтез речи"),
                    ]),
                    Node::Element(Tag::Div, &[("id",Some("tts-model-candidates"))], &[
                    ]),
                ]),
                Node::Element(Tag::Fieldset, &[("class",Some("model-fieldset"))], &[
                    Node::Element(Tag::Legend, &[], &[
                        Node::Text("Исследование игры"),
                    ]),
                    Node::Element(Tag::Div, &[("id",Some("research-model-candidates"))], &[
                    ]),
                ]),
                Node::Element(Tag::P, &[("class",Some("field-hint"))], &[
                    Node::Text("Требования — предварительная оценка по свободной RAM, не гарантия запуска. Совместимость GPU и скорость нужно проверить отдельно. Ручной выбор голоса выключает автоматический режим, чтобы его не перезаписали."),
                ]),
                Node::Text("\n    "),
                Node::Element(Tag::Button, &[("type",Some("button")),("id",Some("models-setup")),("class",Some("button secondary"))], &[
                    Node::Text("Установить Piper и голос"),
                ]),
                Node::Text("\n    "),
                Node::Element(Tag::Details, &[], &[
                    Node::Element(Tag::Summary, &[], &[
                        Node::Text("Другие модели для работы с голосом"),
                    ]),
                    Node::Element(Tag::P, &[], &[
                        Node::Text("XTTS v2 использует образец голоса; требуется отдельно установить совместимый движок и проверить веса, затем назначить WAV персонажу. Однокнопочной установки XTTS пока нет."),
                    ]),
                    Node::Element(Tag::P, &[], &[
                        Node::Element(Tag::A, &[("href",Some("https://huggingface.co/Qwen/Qwen3-TTS-12Hz-0.6B-Base")),("target",Some("_blank")),("rel",Some("noopener noreferrer"))], &[
                            Node::Text("Qwen3-TTS Base · клонирование голоса"),
                        ]),
                        Node::Text(" — перспективная альтернатива; подключение в приложении и совместимость с этим ПК ещё не проверены."),
                    ]),
                    Node::Element(Tag::P, &[], &[
                        Node::Element(Tag::A, &[("href",Some("https://huggingface.co/openai/whisper-small")),("target",Some("_blank")),("rel",Some("noopener noreferrer"))], &[
                            Node::Text("Whisper · распознавание речи"),
                        ]),
                        Node::Text(" — для превращения аудио в текст; в приложении пока не подключён. Это отдельная задача от синтеза голоса."),
                    ]),
                ]),
                Node::Text("\n    "),
                Node::Element(Tag::Details, &[], &[
                    Node::Element(Tag::Summary, &[], &[
                        Node::Text("Облачные LLM в OpenRouter"),
                    ]),
                    Node::Element(Tag::P, &[("id",Some("cloud-model-links"))], &[
                    ]),
                    Node::Element(Tag::P, &[], &[
                        Node::Text("На страницах моделей доступны текущие цены. Выберите OpenRouter в окне «Первый запуск» для исследования игры."),
                    ]),
                ]),
            ]),
            Node::Text("\n  "),
            Node::Element(Tag::Footer, &[("class",Some("dialog-footer"))], &[
                Node::Element(Tag::Button, &[("class",Some("text-link")),("id",Some("refresh-model-plan"))], &[
                    Node::Text("Обновить подбор"),
                ]),
                Node::Element(Tag::Form, &[("method",Some("dialog"))], &[
                    Node::Element(Tag::Button, &[("class",Some("button primary"))], &[
                        Node::Text("Готово"),
                    ]),
                ]),
            ]),
            Node::Text("\n"),
        ]),
        Node::Text("\n"),
        Node::Element(Tag::Dialog, &[("id",Some("appearance-dialog")),("class",Some("material-dialog appearance-dialog")),("aria-labelledby",Some("appearance-title")),("aria-describedby",Some("appearance-description"))], &[
            Node::Text("\n  "),
            Node::Element(Tag::Header, &[("class",Some("dialog-heading"))], &[
                Node::Element(Tag::Div, &[], &[
                    Node::Element(Tag::Span, &[("class",Some("dialog-eyebrow"))], &[
                        Node::Text("ВАША СТУДИЯ"),
                    ]),
                    Node::Element(Tag::H2, &[("id",Some("appearance-title"))], &[
                        Node::Text("Оформление"),
                    ]),
                    Node::Element(Tag::P, &[("id",Some("appearance-description"))], &[
                        Node::Text("Выберите цветовую палитру и режим."),
                    ]),
                ]),
                Node::Element(Tag::Form, &[("method",Some("dialog"))], &[
                    Node::Element(Tag::Button, &[("class",Some("icon-button")),("aria-label",Some("Закрыть оформление")),("autofocus",None)], &[
                        Node::Element(Tag::Svg, &[], &[
                            Node::Element(Tag::Use, &[("href",Some("#i-close"))], &[
                            ]),
                        ]),
                    ]),
                ]),
            ]),
            Node::Text("\n  "),
            Node::Element(Tag::Div, &[("class",Some("dialog-content"))], &[
                Node::Text("\n    "),
                Node::Element(Tag::Fieldset, &[("class",Some("mode-fieldset"))], &[
                    Node::Element(Tag::Legend, &[], &[
                        Node::Text("Режим"),
                    ]),
                    Node::Element(Tag::Div, &[("class",Some("mode-options")),("id",Some("mode-options"))], &[
                        Node::Text("\n      "),
                        Node::Element(Tag::Label, &[], &[
                            Node::Element(Tag::Input, &[("type",Some("radio")),("name",Some("studio-mode")),("value",Some("light"))], &[
                            ]),
                            Node::Element(Tag::Svg, &[], &[
                                Node::Element(Tag::Use, &[("href",Some("#i-sun"))], &[
                                ]),
                            ]),
                            Node::Element(Tag::Span, &[], &[
                                Node::Text("Светлый"),
                            ]),
                        ]),
                        Node::Text("\n      "),
                        Node::Element(Tag::Label, &[], &[
                            Node::Element(Tag::Input, &[("type",Some("radio")),("name",Some("studio-mode")),("value",Some("dark"))], &[
                            ]),
                            Node::Element(Tag::Svg, &[], &[
                                Node::Element(Tag::Use, &[("href",Some("#i-moon"))], &[
                                ]),
                            ]),
                            Node::Element(Tag::Span, &[], &[
                                Node::Text("Тёмный"),
                            ]),
                        ]),
                        Node::Text("\n      "),
                        Node::Element(Tag::Label, &[], &[
                            Node::Element(Tag::Input, &[("type",Some("radio")),("name",Some("studio-mode")),("value",Some("system"))], &[
                            ]),
                            Node::Element(Tag::Svg, &[], &[
                                Node::Element(Tag::Use, &[("href",Some("#i-system"))], &[
                                ]),
                            ]),
                            Node::Element(Tag::Span, &[], &[
                                Node::Text("Как в системе"),
                            ]),
                        ]),
                        Node::Text("\n    "),
                    ]),
                ]),
                Node::Text("\n    "),
                Node::Element(Tag::Details, &[("class",Some("custom-theme"))], &[
                    Node::Element(Tag::Summary, &[], &[
                        Node::Text("Создать свою тему"),
                    ]),
                    Node::Text("\n      "),
                    Node::Element(Tag::Form, &[("id",Some("custom-theme-form"))], &[
                        Node::Text("\n        "),
                        Node::Element(Tag::Label, &[], &[
                            Node::Text("Название "),
                            Node::Element(Tag::Input, &[("id",Some("custom-theme-name")),("type",Some("text")),("required",None),("maxlength",Some("48")),("placeholder",Some("Моя палитра"))], &[
                            ]),
                        ]),
                        Node::Text("\n        "),
                        Node::Element(Tag::Label, &[], &[
                            Node::Text("Основной цвет "),
                            Node::Element(Tag::Input, &[("id",Some("custom-theme-color")),("type",Some("color")),("value",Some("#6750a4"))], &[
                            ]),
                        ]),
                        Node::Text("\n        "),
                        Node::Element(Tag::Button, &[("class",Some("button primary")),("type",Some("submit"))], &[
                            Node::Text("Создать и применить"),
                        ]),
                        Node::Text("\n      "),
                    ]),
                    Node::Text("\n    "),
                ]),
                Node::Text("\n    "),
                Node::Element(Tag::Button, &[("type",Some("button")),("class",Some("text-link")),("id",Some("custom-theme-remove")),("hidden",None)], &[
                    Node::Text("Удалить выбранную пользовательскую тему"),
                ]),
                Node::Text("\n    "),
                Node::Element(Tag::Fieldset, &[("class",Some("palette-fieldset"))], &[
                    Node::Element(Tag::Legend, &[], &[
                        Node::Text("Цветовая палитра "),
                        Node::Element(Tag::Span, &[("id",Some("palette-count"))], &[
                        ]),
                    ]),
                    Node::Element(Tag::Label, &[("class",Some("sr-only")),("for",Some("theme-search"))], &[
                        Node::Text("Найти палитру"),
                    ]),
                    Node::Element(Tag::Input, &[("id",Some("theme-search")),("type",Some("search")),("placeholder",Some("Найти палитру")),("autocomplete",Some("off"))], &[
                    ]),
                    Node::Element(Tag::P, &[("id",Some("theme-search-empty")),("class",Some("field-hint")),("hidden",None)], &[
                        Node::Text("Палитра не найдена."),
                    ]),
                    Node::Element(Tag::Div, &[("class",Some("theme-grid")),("id",Some("theme-grid"))], &[
                    ]),
                ]),
                Node::Text("\n    "),
                Node::Element(Tag::Div, &[("class",Some("appearance-summary"))], &[
                    Node::Element(Tag::Svg, &[], &[
                        Node::Element(Tag::Use, &[("href",Some("#i-palette"))], &[
                        ]),
                    ]),
                    Node::Element(Tag::Span, &[("id",Some("appearance-summary"))], &[
                    ]),
                    Node::Element(Tag::Span, &[], &[
                        Node::Text("Material Design 3"),
                    ]),
                ]),
                Node::Text("\n    "),
                Node::Element(Tag::P, &[("id",Some("appearance-status")),("role",Some("status")),("aria-live",Some("polite"))], &[
                ]),
                Node::Text("\n  "),
            ]),
            Node::Text("\n  "),
            Node::Element(Tag::Footer, &[("class",Some("dialog-footer"))], &[
                Node::Element(Tag::Button, &[("class",Some("text-link")),("id",Some("appearance-reset"))], &[
                    Node::Text("По умолчанию"),
                ]),
                Node::Element(Tag::Form, &[("method",Some("dialog"))], &[
                    Node::Element(Tag::Button, &[("class",Some("button primary"))], &[
                        Node::Text("Готово"),
                    ]),
                ]),
            ]),
            Node::Text("\n"),
        ]),
        Node::Text("\n"),
        Node::Element(Tag::Dialog, &[("id",Some("licenses-dialog")),("class",Some("material-dialog licenses-dialog")),("aria-labelledby",Some("licenses-title"))], &[
            Node::Text("\n  "),
            Node::Element(Tag::Header, &[("class",Some("dialog-heading"))], &[
                Node::Element(Tag::Div, &[], &[
                    Node::Element(Tag::Span, &[("class",Some("dialog-eyebrow"))], &[
                        Node::Text("ANYGAMEVOICE"),
                    ]),
                    Node::Element(Tag::H2, &[("id",Some("licenses-title"))], &[
                        Node::Text("О проекте и лицензиях"),
                    ]),
                ]),
                Node::Element(Tag::Form, &[("method",Some("dialog"))], &[
                    Node::Element(Tag::Button, &[("class",Some("icon-button")),("aria-label",Some("Закрыть лицензии")),("autofocus",None)], &[
                        Node::Element(Tag::Svg, &[], &[
                            Node::Element(Tag::Use, &[("href",Some("#i-close"))], &[
                            ]),
                        ]),
                    ]),
                ]),
            ]),
            Node::Text("\n  "),
            Node::Element(Tag::Div, &[("class",Some("dialog-content license-content"))], &[
                Node::Text("\n    "),
                Node::Element(Tag::P, &[], &[
                    Node::Text("AnyGameVoice — открытая локальная студия озвучки. Код приложения распространяется по "),
                    Node::Element(Tag::A, &[("href",Some("/assets/licenses/Apache-2.0.txt")),("target",Some("_blank")),("rel",Some("noopener"))], &[
                        Node::Text("Apache License 2.0"),
                    ]),
                    Node::Text("."),
                ]),
                Node::Text("\n    "),
                Node::Element(Tag::P, &[], &[
                    Node::Text("Copyright 2025 AnyGameVoice Contributors."),
                ]),
                Node::Text("\n    "),
                Node::Element(Tag::H3, &[], &[
                    Node::Text("Интерфейс"),
                ]),
                Node::Element(Tag::P, &[], &[
                    Node::Text("Палитры: Material Colors 0.5.0 (Rust), MIT / Apache 2.0; алгоритмы Material Color Utilities, Copyright 2021 Google LLC. Шрифт Manrope — "),
                    Node::Element(Tag::A, &[("href",Some("/assets/fonts/OFL.txt")),("target",Some("_blank")),("rel",Some("noopener"))], &[
                        Node::Text("SIL Open Font License 1.1"),
                    ]),
                    Node::Text(". Палитры создаются локально, без отправки данных."),
                ]),
                Node::Text("\n    "),
                Node::Element(Tag::H3, &[], &[
                    Node::Text("Движки и модели"),
                ]),
                Node::Element(Tag::P, &[], &[
                    Node::Text("Piper устанавливается отдельно и вызывается как внешняя программа. Современный piper-tts использует GPL-3.0-or-later и не входит в сборку приложения. Другие движки и голосовые модели имеют собственные лицензии."),
                ]),
                Node::Text("\n    "),
                Node::Element(Tag::P, &[], &[
                    Node::Element(Tag::A, &[("href",Some("/assets/licenses/THIRD_PARTY_NOTICES.txt")),("target",Some("_blank")),("rel",Some("noopener"))], &[
                        Node::Text("Уведомления о сторонних компонентах"),
                    ]),
                ]),
                Node::Text("\n  "),
            ]),
            Node::Element(Tag::Footer, &[("class",Some("dialog-footer"))], &[
                Node::Element(Tag::Span, &[], &[
                    Node::Text("0.1.1"),
                ]),
                Node::Element(Tag::Form, &[("method",Some("dialog"))], &[
                    Node::Element(Tag::Button, &[("class",Some("button primary"))], &[
                        Node::Text("Закрыть"),
                    ]),
                ]),
            ]),
            Node::Text("\n"),
        ]),
        Node::Text("\n"),
        Node::Element(Tag::Dialog, &[("id",Some("folder-picker")),("class",Some("material-dialog folder-picker")),("aria-labelledby",Some("folder-picker-title"))], &[
            Node::Text("\n  "),
            Node::Element(Tag::Header, &[("class",Some("dialog-heading"))], &[
                Node::Element(Tag::Div, &[], &[
                    Node::Element(Tag::Span, &[("class",Some("dialog-eyebrow"))], &[
                        Node::Text("ПАПКА ИГРЫ"),
                    ]),
                    Node::Element(Tag::H2, &[("id",Some("folder-picker-title"))], &[
                        Node::Text("Выберите папку игры"),
                    ]),
                    Node::Element(Tag::P, &[], &[
                        Node::Text("Откройте нужный каталог и нажмите «Открыть эту папку»."),
                    ]),
                ]),
                Node::Element(Tag::Form, &[("method",Some("dialog"))], &[
                    Node::Element(Tag::Button, &[("class",Some("icon-button")),("aria-label",Some("Закрыть выбор папки"))], &[
                        Node::Element(Tag::Svg, &[], &[
                            Node::Element(Tag::Use, &[("href",Some("#i-close"))], &[
                            ]),
                        ]),
                    ]),
                ]),
            ]),
            Node::Text("\n  "),
            Node::Element(Tag::Div, &[("class",Some("dialog-content"))], &[
                Node::Text("\n    "),
                Node::Element(Tag::Form, &[("id",Some("folder-path-form")),("class",Some("source-form"))], &[
                    Node::Element(Tag::Input, &[("id",Some("folder-path")),("aria-label",Some("Путь к папке")),("autocomplete",Some("off")),("spellcheck",Some("false")),("autofocus",None)], &[
                    ]),
                    Node::Element(Tag::Button, &[("class",Some("button secondary")),("type",Some("submit"))], &[
                        Node::Text("Перейти"),
                    ]),
                ]),
                Node::Text("\n    "),
                Node::Element(Tag::Div, &[("id",Some("folder-shortcuts")),("class",Some("folder-shortcuts")),("aria-label",Some("Найденные игровые библиотеки")),("hidden",None)], &[
                ]),
                Node::Text("\n    "),
                Node::Element(Tag::Button, &[("class",Some("text-link")),("id",Some("folder-up")),("type",Some("button"))], &[
                    Node::Text("На уровень выше"),
                ]),
                Node::Text("\n    "),
                Node::Element(Tag::P, &[("id",Some("folder-error")),("class",Some("notice error")),("role",Some("alert")),("hidden",None)], &[
                ]),
                Node::Text("\n    "),
                Node::Element(Tag::Div, &[("id",Some("folder-list")),("class",Some("folder-list")),("aria-label",Some("Папки")),("aria-live",Some("polite"))], &[
                ]),
                Node::Text("\n  "),
            ]),
            Node::Text("\n  "),
            Node::Element(Tag::Footer, &[("class",Some("dialog-footer"))], &[
                Node::Element(Tag::Form, &[("method",Some("dialog"))], &[
                    Node::Element(Tag::Button, &[("class",Some("text-link"))], &[
                        Node::Text("Отмена"),
                    ]),
                ]),
                Node::Element(Tag::Button, &[("class",Some("button primary")),("id",Some("folder-select")),("type",Some("button")),("disabled",None)], &[
                    Node::Text("Открыть эту папку"),
                ]),
            ]),
            Node::Text("\n"),
        ]),
        Node::Text("\n"),
        Node::Element(Tag::Input, &[("id",Some("project-file")),("class",Some("sr-only")),("type",Some("file")),("accept",Some("application/json,.json")),("tabindex",Some("-1"))], &[
        ]),
        Node::Text("\n"),
    ]),
    Node::Text("\n"),
]);
