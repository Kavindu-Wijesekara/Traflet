.pragma library

var SPAN_MS = 5 * 60 * 1000;

// Same cut-offs as the app, so both show the same figure.
function bytes(value) {
    var n = value > 0 ? Math.round(value) : 0;
    if (n < 1000)
        return n + " B";
    if (n < 999500)
        return (n / 1e3).toFixed(0) + " KB";
    if (n < 9950000)
        return (n / 1e6).toFixed(1) + " MB";
    if (n < 999500000)
        return (n / 1e6).toFixed(0) + " MB";
    return (n / 1e9).toFixed(1) + " GB";
}

function speed(value) {
    return bytes(value) + "/s";
}

// Returns null unless the text is a Status object.
function parseStatus(text) {
    var status;
    try {
        status = JSON.parse(text);
    } catch (e) {
        return null;
    }
    if (!status || typeof status.collector !== "string")
        return null;
    status.points = status.points || [];
    status.now = status.now || [];
    status.today = status.today || [];
    status.plan = status.plan || null;
    return status;
}

function visible(points) {
    return points.filter(function (p) { return p.age_ms <= SPAN_MS; });
}

function peak(points) {
    return visible(points).reduce(function (top, p) { return Math.max(top, p.down, p.up); }, 0);
}

// The next 1, 2 or 5 step at or above the value, at least 10 KB/s.
function axisTop(value) {
    var step = 10000;
    while (true) {
        if (value <= step)
            return step;
        if (value <= step * 2)
            return step * 2;
        if (value <= step * 5)
            return step * 5;
        step *= 10;
    }
}

function linePoints(points, field, width, height, top) {
    return visible(points).map(function (p) {
        return {
            x: width - width * p.age_ms / SPAN_MS,
            y: height - height * Math.min(p[field] / top, 1)
        };
    });
}

// "none" | "ok" | "warning" (on course to pass the limit) | "over"
function planState(plan) {
    if (!plan || !plan.limit_bytes)
        return "none";
    if (plan.used >= plan.limit_bytes)
        return "over";
    return plan.projected > plan.limit_bytes ? "warning" : "ok";
}
