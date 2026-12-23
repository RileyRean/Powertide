import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import "Words.js" as Words
import "RuleWords.js" as RuleWords

Kirigami.Dialog {
    id: editor
    required property var page
    property int index: -1
    property var draft: ({name: "", when: [], then: {}})
    property bool named: false
    property bool alsoOnBattery: false
    property bool more: false
    property string problem: ""
    readonly property bool otherwise: draft.when.length > 0 && RuleWords.isOtherwise(draft)
    readonly property bool asksBattery: page.hasBattery && !otherwise && !RuleWords.isBattery(draft) && !RuleWords.pluggedOnly(draft)

    title: index < 0 ? "New Rule" : "Edit Rule"
    preferredWidth: Kirigami.Units.gridUnit * 30
    padding: Kirigami.Units.largeSpacing * 2
    standardButtons: Kirigami.Dialog.NoButton
    customFooterActions: [
        Kirigami.Action { text: "OK"; icon.name: "dialog-ok"; onTriggered: editor.finish() },
        Kirigami.Action { text: "Cancel"; icon.name: "dialog-cancel"; onTriggered: editor.close() }
    ]

    function create(rule) {
        index = -1
        named = false
        alsoOnBattery = false
        show(Object.assign({name: "", enabled: true, any: false, after: 0, hold: 0}, JSON.parse(JSON.stringify(rule))))
    }
    function edit(i) {
        index = i
        named = true
        alsoOnBattery = RuleWords.beatsSaving(page.cfg.rules, i)
        show(JSON.parse(JSON.stringify(page.cfg.rules[i])))
    }
    function show(rule) {
        problem = ""
        more = rule.when.length > 1 || rule.after > 0
        draft = rule
        open()
    }
    // Changes the draft and lets everything on screen follow.
    function set(edit) {
        edit(draft)
        problem = ""
        draft = JSON.parse(JSON.stringify(draft))
    }
    function finish() {
        const rule = JSON.parse(JSON.stringify(draft)), rules = page.cfg.rules, t = rule.then
        const taken = n => rules.some((r, i) => i !== index && r.name === n)
        rule.name = (named ? rule.name : RuleWords.name(rule, page.apps, page.dev)).trim()
        if (!named) for (let n = 2, start = rule.name; taken(rule.name); n++) rule.name = start + " " + n
        const time = rule.when.filter(c => c.kind === "time_between").map(c => c.value)
        if (rule.when.some(c => c.kind === "app_running" && !c.value)) problem = "Choose an app first."
        else if (time.some(v => !/^([01]?\d|2[0-3]):[0-5]\d-([01]?\d|2[0-3]):[0-5]\d$/.test(v))) problem = "Write times like 22:00 and 07:00."
        else if (!t.profile && !t.refresh && (t.brightness === null || t.brightness === undefined)) problem = "Choose at least one thing for the rule to do."
        else if (!rule.name) problem = "Give the rule a name."
        else if (taken(rule.name)) problem = "Another rule already has this name."
        else {
            const i = index, moved = i < 0 || (asksBattery && alsoOnBattery !== RuleWords.beatsSaving(rules, i))
            page.change(c => {
                if (!moved) { c.rules[i] = rule; return }
                if (i >= 0) c.rules.splice(i, 1)
                c.rules.splice(RuleWords.place(c.rules, rule, asksBattery && alsoOnBattery), 0, rule)
            })
            close()
        }
    }

    component Section: Kirigami.Heading { level: 4; Layout.topMargin: Kirigami.Units.largeSpacing }

    // One setting: a label, a choice, and the reason when this device can't do it.
    component Choice: RowLayout {
        id: choice
        property string what
        property string label
        property var options // [[value, text]]
        readonly property bool can: Words.can(editor.page.dev, what)
        readonly property var value: editor.draft.then[what] === undefined ? null : editor.draft.then[what]
        spacing: Kirigami.Units.largeSpacing
        QQC2.Label { text: choice.label; opacity: choice.can ? 1 : 0.6; Layout.preferredWidth: Kirigami.Units.gridUnit * 7 }
        QQC2.ComboBox {
            enabled: choice.can
            Accessible.name: choice.label
            Layout.preferredWidth: Kirigami.Units.gridUnit * 12
            function kept() {
                const here = Words.pills({[choice.what]: choice.value}, editor.page.dev)[0].text
                return choice.what === "profile" ? Words.profiles[choice.value] + ", here " + here : here
            }
            // A value from the rule file that is not in the list is still shown and kept.
            readonly property var all: choice.value === null || choice.options.some(o => o[0] === choice.value) ? choice.options
                : choice.options.concat([[choice.value, kept()]])
            model: all.map(o => o[1])
            currentIndex: all.findIndex(o => o[0] === choice.value)
            onActivated: i => { const v = all[i][0]; editor.set(d => d.then[choice.what] = v) }
        }
        QQC2.Label { visible: !choice.can; text: Words.why(choice.what, editor.page.dev); font: Kirigami.Theme.smallFont; opacity: 0.75; wrapMode: Text.WordWrap; Layout.fillWidth: true }
    }

    ColumnLayout {
        spacing: Kirigami.Units.smallSpacing

        Section { text: "When"; Layout.topMargin: 0 }
        QQC2.Label { visible: editor.otherwise; text: "No other rule applies"; opacity: 0.75 }
        Repeater {
            model: editor.otherwise ? [] : editor.draft.when
            RowLayout {
                id: row
                required property var modelData
                required property int index
                readonly property var kind: RuleWords.kind(modelData.kind)
                function value(v) { const i = index; editor.set(d => d.when[i].value = String(v)) }
                QQC2.Label { visible: editor.draft.when.length > 1; text: row.index === 0 ? "" : editor.draft.any ? "or" : "and"; opacity: 0.75; Layout.preferredWidth: Kirigami.Units.gridUnit * 1.8 }
                QQC2.ComboBox {
                    Layout.preferredWidth: Kirigami.Units.gridUnit * 13
                    Accessible.name: "Condition"
                    model: RuleWords.kinds.map(k => k.label)
                    currentIndex: RuleWords.kinds.findIndex(k => k.kind === row.modelData.kind)
                    onActivated: i => { const k = RuleWords.kinds[i], at = row.index; editor.set(d => d.when[at] = {kind: k.kind, value: k.value || ""}) }
                }
                AppPicker {
                    visible: row.modelData.kind === "app_running"
                    value: visible ? row.modelData.value : ""
                    apps: editor.page.apps
                    onPicked: v => row.value(v)
                }
                QQC2.SpinBox {
                    visible: row.kind.unit !== undefined
                    from: 5; to: 100; stepSize: 5; editable: true
                    value: visible ? Number(row.modelData.value) : 5
                    textFromValue: v => v + "%"
                    valueFromText: t => parseInt(t) || 5
                    onValueModified: row.value(value)
                }
                Repeater {
                    model: row.modelData.kind === "time_between" ? row.modelData.value.split("-") : []
                    QQC2.TextField {
                        required property string modelData
                        required property int index
                        implicitWidth: Kirigami.Units.gridUnit * 4
                        text: modelData
                        Accessible.name: index === 0 ? "From" : "Until"
                        onEditingFinished: { if (text === modelData) return; const t = row.modelData.value.split("-"); t[index] = text.trim(); row.value(t.join("-")) }
                    }
                }
                QQC2.ToolButton {
                    visible: editor.draft.when.length > 1
                    icon.name: "list-remove"; text: "Remove this condition"; display: QQC2.AbstractButton.IconOnly
                    onClicked: { const i = row.index; editor.set(d => d.when.splice(i, 1)) }
                }
            }
        }

        Section { text: "Do this" }
        Choice {
            what: "profile"; label: "Power profile"
            options: [[null, "Don't change"]].concat((editor.page.dev.profiles.length ? editor.page.dev.profiles : ["power-saver", "balanced", "performance"]).map(p => [p, Words.profiles[p] || p]))
        }
        Choice {
            what: "refresh"; label: "Screen"
            options: [[null, "Don't change"], ["saver", Words.hz("saver", editor.page.dev) + ", saves power"], ["max", Words.hz("max", editor.page.dev) + ", smoothest"], ["normal", "Your usual rate"]]
        }
        Choice {
            what: "brightness"; label: "Brightness"
            options: [[null, "Don't change"]].concat([20, 30, 40, 50, 60, 70, 80].map(b => [b, "At most " + b + "%"]))
        }
        QQC2.CheckBox {
            visible: editor.asksBattery
            Layout.topMargin: Kirigami.Units.smallSpacing
            text: "Also on battery, instead of saving power"
            checked: editor.alsoOnBattery
            onToggled: { editor.alsoOnBattery = checked; checked = Qt.binding(() => editor.alsoOnBattery) }
        }

        QQC2.ToolButton {
            Layout.topMargin: Kirigami.Units.largeSpacing
            icon.name: editor.more ? "arrow-up" : "arrow-down"
            text: editor.more ? "Fewer options" : "More options"
            onClicked: editor.more = !editor.more
        }
        ColumnLayout {
            visible: editor.more
            RowLayout {
                visible: !editor.otherwise
                QQC2.Button { text: "Add Condition"; icon.name: "list-add"; onClicked: editor.set(d => d.when.push({kind: "on_ac", value: ""})) }
                QQC2.ComboBox {
                    visible: editor.draft.when.length > 1
                    Accessible.name: "How conditions combine"
                    Layout.preferredWidth: Kirigami.Units.gridUnit * 12
                    model: ["All must be true", "One is enough"]
                    currentIndex: editor.draft.any ? 1 : 0
                    onActivated: i => editor.set(d => d.any = i === 1)
                }
            }
            RowLayout {
                visible: !editor.otherwise
                QQC2.Label { text: "Start after"; Layout.preferredWidth: Kirigami.Units.gridUnit * 7 }
                QQC2.SpinBox { to: 3600; editable: true; value: editor.draft.after || 0; Accessible.name: "Start after, in seconds"; onValueModified: { const v = value; editor.set(d => d.after = v) } }
                QQC2.Label { text: "seconds" }
            }
            RowLayout {
                visible: !editor.otherwise
                QQC2.Label { text: "Keep going for"; Layout.preferredWidth: Kirigami.Units.gridUnit * 7 }
                QQC2.SpinBox { to: 3600; editable: true; value: editor.draft.hold || 0; Accessible.name: "Keep going for, in seconds"; onValueModified: { const v = value; editor.set(d => d.hold = v) } }
                QQC2.Label { text: "seconds after it ends" }
            }
            RowLayout {
                QQC2.Label { text: "Name"; Layout.preferredWidth: Kirigami.Units.gridUnit * 7 }
                QQC2.TextField {
                    Layout.fillWidth: true
                    Accessible.name: "Name"
                    text: editor.named ? editor.draft.name : RuleWords.name(editor.draft, editor.page.apps, editor.page.dev)
                    onTextEdited: { editor.draft.name = text; editor.named = true }
                }
            }
        }

        Kirigami.Separator { Layout.fillWidth: true; Layout.topMargin: Kirigami.Units.largeSpacing }
        QQC2.Label {
            readonly property var does: Words.pills(editor.draft.then, editor.page.dev).filter(p => p.can).map(p => p.what === "brightness" ? p.text.toLowerCase() : p.text)
            text: editor.problem || RuleWords.when(editor.draft, editor.page.apps) + ": " + (does.length ? Words.list(does) : "choose what to do")
            color: editor.problem ? Kirigami.Theme.negativeTextColor : Kirigami.Theme.textColor
            textFormat: Text.PlainText
            wrapMode: Text.WordWrap
            Layout.fillWidth: true
        }
    }
}
