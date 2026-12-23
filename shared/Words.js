// Plain words for what Powertide reads and decides. Used by the tray popup and the settings page.
.pragma library

var profiles = {"power-saver": "Power Save", "balanced": "Balanced", "performance": "Performance"}

function parse(text, fallback) {
    try { return text ? JSON.parse(text) : fallback } catch (e) { return fallback }
}

// The screens that can change their rate.
function switchable(dev) { return (dev.screens || []).filter(s => s.rates.length > 1) }

// What this device can switch. Everything counts as possible until the device has been read.
function can(dev, what) {
    if (dev.model === undefined) return true
    return what === "profile" ? dev.profiles.length > 0 : what === "refresh" ? switchable(dev).length > 0 : dev.brightness === true
}
function why(what, dev) {
    return what === "profile" ? "Power profiles don't work here, see Checkup"
         : what === "refresh" ? ((dev.screens || []).length > 1 ? "Your screens have one rate each" : "This screen has only one rate")
         : "No screen here can be dimmed"
}

// The rate a wish means on one screen. A number that the screen doesn't have becomes the next lower one.
function rateOn(value, screen) {
    if (value === "saver") return screen.saver_hz
    if (value === "max") return screen.rates[screen.rates.length - 1]
    const lower = screen.rates.filter(r => r <= Number(value))
    return lower.length ? lower[lower.length - 1] : screen.rates[0]
}

function hz(value, dev) {
    if (value === "normal") return "Your usual rate"
    const real = switchable(dev).map(s => rateOn(value, s)).filter((r, i, all) => all.indexOf(r) === i)
    if (real.length === 1) return real[0] + " Hz"
    return value === "max" ? "Highest rate" : value === "saver" ? "Battery-friendly rate" : value + " Hz or lower"
}

// The profile a wish means here. Not every device has all three, so the nearest calmer one is used.
function profileOn(value, dev) {
    const have = dev.profiles || []
    if (!have.length || have.indexOf(value) >= 0) return value
    const order = ["performance", "balanced", "power-saver"]
    return order.slice(order.indexOf(value)).find(p => have.indexOf(p) >= 0) || have[0]
}

// The settings of a rule or decision in a few words each: [{what, text, can}].
function pills(then, dev) {
    let out = []
    const add = (what, text) => out.push({what: what, text: text, can: can(dev, what)})
    if (then.profile) { const p = profileOn(then.profile, dev); add("profile", profiles[p] || p) }
    if (then.refresh) add("refresh", hz(then.refresh, dev))
    if (then.brightness !== null && then.brightness !== undefined)
        add("brightness", Number(then.brightness) >= 100 ? "Any brightness" : "Brightness up to " + then.brightness + "%")
    return out
}

function values(decision) {
    const v = s => s ? s.value : null
    return {profile: v(decision.profile), refresh: v(decision.refresh), brightness: v(decision.brightness)}
}

function list(parts) {
    return parts.length < 2 ? parts.join("") : parts.slice(0, -1).join(", ") + " and " + parts[parts.length - 1]
}

// What would really be different from now, as one sentence.
function sentence(now, dev) {
    if (now.power.on_ac === undefined || dev.model === undefined) return "Reading…"
    const d = values(now.decision)
    let out = []
    if (d.profile && can(dev, "profile") && profileOn(d.profile, dev) !== now.profile) out.push("use " + profiles[profileOn(d.profile, dev)])
    if (d.refresh && d.refresh !== "normal") {
        const named = dev.screens.length > 1
        for (const s of switchable(dev)) {
            const goal = rateOn(d.refresh, s)
            if (s.current_hz !== goal) out.push("run " + (named ? s.label.replace("Built-in", "the built-in") : "the screen") + " at " + goal + " Hz")
        }
    }
    if (d.brightness && can(dev, "brightness") && now.brightness > Number(d.brightness)) out.push("lower brightness to " + d.brightness + "%")
    return out.length ? "Would " + list(out) + "." : "Nothing would need to change right now."
}

// The popup's and settings page's main line: what is in effect, or what would be.
function headline(now, dev) {
    if (!now.control || !now.control.on) return sentence(now, dev)
    if (!now.control.running) return "Full control stopped after a problem. Your earlier settings are back. Turn it off and on to try again."
    const names = {profile: "power profile", rate: "refresh rate", brightness: "brightness"}
    const own = (now.control.changed || []).map(k => names[k.split(":")[0]]).filter((n, i, a) => a.indexOf(n) === i)
    if (own.length) return "In control, except for the " + list(own) + ", which was changed outside your rules. It stays that way until your rules want something else."
    const parts = pills(values(now.decision), dev).filter(p => p.can).map(p => p.what === "brightness" ? p.text.toLowerCase() : p.what === "refresh" && p.text === "Your usual rate" ? "your usual rate" : p.text)
    return parts.length ? "In control: " + list(parts) + "." : "In control. Nothing needs to change right now."
}
// The mode that counts now, for the big coloured card: its profile, name and reason. In the preview nothing is applied, and the
// first line says so.
function hero(now) {
    const d = now.decision.profile, on = (now.control || {}).on === true, byHand = now.mode && now.mode !== "auto"
    if (now.power.on_ac === undefined) return {profile: "", lead: "", name: "Reading…", why: ""}
    const lead = byHand ? (on ? "Picked by hand" : "Preview: you picked") : on ? "Chosen by Auto" : "Preview: Auto would choose"
    if (!d) return {profile: "", lead: lead, name: "No mode", why: "No rule sets a power profile right now."}
    const why = byHand ? "" : d.because === "Otherwise" ? "No other rule applies." : "Because of your rule \"" + d.because + "\"."
    return {profile: d.value, lead: lead, name: ({"power-saver": "Silent", "balanced": "Balanced", "performance": "Turbo"})[d.value] || d.value, why: why}
}
function trouble(now) {
    const names = {profile: "the power profile", rate: "the refresh rate", brightness: "the brightness"}
    const all = ((now.control || {}).failed || []).map(k => names[k.split(":")[0]]).filter((n, i, a) => a.indexOf(n) === i)
    return all.length ? "Could not change " + list(all) + "." : ""
}

// Which rule or mode decides each setting: [{name, text, because}].
function reasons(now, dev) {
    const names = {profile: "Power profile", refresh: "Screen", brightness: "Brightness"}
    return ["profile", "refresh", "brightness"].filter(k => now.decision[k] && can(dev, k)).map(k => ({
        name: names[k], text: pills({[k]: now.decision[k].value}, dev)[0].text.replace("Brightness up", "Up"), because: now.decision[k].because}))
}

function deciding(now, name) {
    return ["profile", "refresh", "brightness"].some(k => now.decision[k] && now.decision[k].because === name)
}

function source(p) {
    if (p.on_ac === undefined) return "Reading…"
    if (!p.has_battery) return "Plugged in"
    return (p.on_ac ? "Plugged in, " : "On battery, ") + p.percent + "%"
}

function duration(hours) {
    const m = Math.round(hours * 60)
    if (m < 60) return m + " min"
    return Math.floor(m / 60) + " h" + (m < 600 && m % 60 ? " " + m % 60 + " min" : "")
}
