// What the rule list and the rule editor both need to know about rules.
.pragma library
.import "Words.js" as Words

// value: what a new condition starts with. unit: shown behind a number.
var kinds = [
    {kind: "app_running", label: "An app is open", value: "", icon: "applications-all"},
    {kind: "game_running", label: "A Steam game is running", icon: "applications-games"},
    {kind: "heavy_app", label: "A heavy app is running", icon: "applications-engineering"},
    {kind: "installer_working", label: "Something is being installed", icon: "system-software-install"},
    {kind: "cpu_above", label: "Processor use is above", value: "35", unit: "%", icon: "cpu"},
    {kind: "on_battery", label: "On battery", icon: "battery-060"},
    {kind: "battery_below", label: "Battery is below", value: "20", unit: "%", icon: "battery-020"},
    {kind: "on_ac", label: "Plugged in", icon: "battery-full-charging"},
    {kind: "draining_on_ac", label: "Battery drains while plugged in", icon: "battery-040"},
    {kind: "time_between", label: "The time is between", value: "22:00-07:00", icon: "clock"}
]
function kind(name) { return kinds.find(k => k.kind === name) || {kind: name, label: name === "always" ? "No other rule applies" : name, icon: "system-run"} }

function app(value, apps) {
    const id = value.indexOf("app:") === 0 ? value.slice(4) : ""
    return apps.find(a => id && a.id.toLowerCase() === id.toLowerCase()) || {id: "", name: id || value, icon: "application-x-executable"}
}

function condition(c, apps) {
    if (c.kind === "app_running") return c.value ? app(c.value, apps).name + " is open" : "An app is open"
    if (c.kind === "time_between") return "The time is between " + c.value.replace("-", " and ")
    const k = kind(c.kind)
    return k.label + (k.unit ? " " + c.value + k.unit : "")
}
function when(rule, apps) {
    const parts = rule.when.map((c, i) => {
        const text = condition(c, apps)
        return i === 0 || (c.kind === "app_running" && c.value) ? text : text[0].toLowerCase() + text.slice(1)
    })
    return parts.join(rule.any ? " or " : " and ") || "Never"
}

function isOtherwise(rule) { return rule.when.length > 0 && rule.when.every(c => c.kind === "always") }
function isBattery(rule) { return rule.when.some(c => ["on_battery", "battery_below", "draining_on_ac"].indexOf(c.kind) >= 0) }
// The first rule that saves whenever the device is on battery. Rules above it also count on battery.
function saverAt(rules) { return rules.findIndex(r => r.enabled && r.when.length === 1 && r.when[0].kind === "on_battery") }
function pluggedOnly(rule) { return !rule.any && rule.when.some(c => c.kind === "on_ac") }

// True for a rule that takes over a setting from battery saving.
function beatsSaving(rules, index) {
    const at = saverAt(rules), r = rules[index]
    if (at < 0 || index >= at || !r.enabled || isBattery(r) || pluggedOnly(r)) return false
    const has = (x, k) => x.then[k] !== null && x.then[k] !== undefined
    return ["profile", "refresh", "brightness"].some(k => has(r, k) && has(rules[at], k))
}

// Where a new or changed rule belongs: battery rules and rules that also count on battery go first.
function place(rules, rule, alsoOnBattery) {
    if (isBattery(rule) || alsoOnBattery) return 0
    let at = 0
    rules.forEach((r, i) => { if (isBattery(r)) at = i + 1 })
    return at
}

function name(rule, apps, dev) {
    const c = rule.when[0]
    const start = !c ? "Rule" : c.kind === "app_running" ? app(c.value, apps).name || "App" : c.kind === "time_between" ? c.value.replace("-", " to ") : condition(c, apps)
    const does = Words.pills(rule.then, dev).filter(p => p.can)
    return start + (does.length ? ": " + does[0].text : "")
}

var templates = [
    {label: "Full Speed for an App…", icon: "speedometer", rule: {when: [{kind: "app_running", value: ""}], hold: 120, then: {profile: "performance", refresh: "max"}}},
    {label: "Save Power While an App Is Open…", icon: "battery-profile-powersave", rule: {when: [{kind: "app_running", value: ""}], then: {profile: "power-saver", refresh: "saver"}}},
    {label: "Quiet at Night…", icon: "weather-clear-night", rule: {when: [{kind: "time_between", value: "22:00-07:00"}], then: {profile: "power-saver", refresh: "saver", brightness: 40}}},
    {label: "Extra Saving on Low Battery…", icon: "battery-020", rule: {when: [{kind: "battery_below", value: "20"}, {kind: "on_battery", value: ""}], then: {profile: "power-saver", refresh: "saver", brightness: 30}}},
    {label: "Your Own Rule…", icon: "list-add", rule: {when: [{kind: "app_running", value: ""}], then: {}}}
]
