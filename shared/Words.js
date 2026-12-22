// Plain words for what Powertide reads and decides. Used by the tray popup and the settings page.
.pragma library

var profiles = {"power-saver": "Power Save", "balanced": "Balanced", "performance": "Performance"}

function parse(text, fallback) {
    try { return text ? JSON.parse(text) : fallback } catch (e) { return fallback }
}

function rates(dev) {
    let all = []
    for (const s of dev.screens || []) for (const r of s.rates) if (all.indexOf(r) < 0) all.push(r)
    return all.sort((a, b) => a - b)
}

// What this device can switch. Everything counts as possible until the device has been read.
function can(dev, what) {
    if (dev.model === undefined) return true
    return what === "profile" ? dev.profiles.length > 0 : what === "refresh" ? rates(dev).length > 1 : dev.brightness === true
}
function why(what) {
    return what === "profile" ? "Needs the power profile service, see Checkup"
         : what === "refresh" ? "This screen has only one rate" : "No built-in screen brightness found"
}

function hz(value, dev) {
    const all = rates(dev)
    if (value === "max") return all.length ? all[all.length - 1] + " Hz" : "Highest rate"
    if (value === "saver") return dev.saver_hz ? dev.saver_hz + " Hz" : "Battery-friendly rate"
    return value === "normal" ? "Your usual rate" : value + " Hz"
}

// The settings of a rule or decision in a few words each: [{what, text, can}].
function pills(then, dev) {
    let out = []
    const add = (what, text) => out.push({what: what, text: text, can: can(dev, what)})
    if (then.profile) add("profile", profiles[then.profile] || then.profile)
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
    if (d.profile && can(dev, "profile")) out.push("use " + profiles[d.profile])
    if (d.refresh && d.refresh !== "normal" && can(dev, "refresh")) {
        const goal = hz(d.refresh, dev)
        if (!dev.screens.some(s => s.current_hz + " Hz" === goal)) out.push("run the screen at " + goal)
    }
    if (d.brightness && can(dev, "brightness") && now.brightness > Number(d.brightness)) out.push("lower brightness to " + d.brightness + "%")
    return out.length ? "Would " + list(out) + "." : "Nothing would need to change right now."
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
