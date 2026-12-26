.pragma library

var SPAN_MS = 5 * 60 * 1000;

// Decimal cut-offs match the app, so both show the same figure. Binary is what
// Plasma's own network monitor shows.
function bytes(value, binary) {
    var k = binary ? 1024 : 1000;
    var suffix = binary ? "iB" : "B";
    var n = value > 0 ? Math.round(value) : 0;
    if (n < k)
        return n + " B";
    if (n < (k - 0.5) * k)
        return (n / k).toFixed(0) + " K" + suffix;
    if (n < 9.95 * k * k)
        return (n / (k * k)).toFixed(1) + " M" + suffix;
    if (n < (k - 0.5) * k * k)
        return (n / (k * k)).toFixed(0) + " M" + suffix;
    return (n / (k * k * k)).toFixed(1) + " G" + suffix;
}

function speed(value, binary) {
    return bytes(value, binary) + "/s";
}

// For a vertical panel: "1.8M".
function short(value, binary) {
    return bytes(value, binary).replace(/ |i?B$/g, "");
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

// The next round step (1, 2, 5, 10 ... 500 of a unit) at or above the value,
// at least 10 K per second.
function axisTop(value, binary) {
    var k = binary ? 1024 : 1000;
    var steps = [1, 2, 5, 10, 20, 50, 100, 200, 500];
    for (var unit = k; ; unit *= k) {
        for (var i = 0; i < steps.length; i++) {
            var top = steps[i] * unit;
            if (top >= 10 * k && value <= top)
                return top;
        }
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

// "Default" with an explicit mode, then each fixed theme, light and dark. The
// same values as app/src/lib/themes.ts (ground, ink, ink-2, down, up).
var THEMES = {
    system: {
        light: { bg: "#f6f8fc", text: "#14213a", dim: "#53617b", down: "#1f74e0", up: "#e0559a" },
        dark: { bg: "#0f1a2e", text: "#edf2fb", dim: "#a3b1ca", down: "#3d95f5", up: "#e8609f" }
    },
    midnight: {
        light: { bg: "#f4f1fd", text: "#140e30", dim: "#605b76", down: "#5b3fd9", up: "#0b7d73" },
        dark: { bg: "#0d0920", text: "#eeeeef", dim: "#9f9ea7", down: "#a08cff", up: "#3fd9c4" }
    },
    ocean: {
        light: { bg: "#eef8f9", text: "#011a1e", dim: "#4f6366", down: "#067487", up: "#a85400" },
        dark: { bg: "#06232b", text: "#eef0f0", dim: "#abb5b7", down: "#22b8cf", up: "#ffb454" }
    },
    forest: {
        light: { bg: "#f2f7ee", text: "#061a0e", dim: "#546358", down: "#1b7440", up: "#845d00" },
        dark: { bg: "#101d16", text: "#eeefef", dim: "#aeb2b0", down: "#4ccf7f", up: "#e0b44c" }
    },
    sunset: {
        light: { bg: "#fdf2ec", text: "#290d05", dim: "#715b54", down: "#b93d18", up: "#7040c4" },
        dark: { bg: "#241521", text: "#f0efef", dim: "#afa9ad", down: "#ff7a59", up: "#b58cff" }
    },
    mono: {
        light: { bg: "#f5f5f5", text: "#080808", dim: "#5b5b5b", down: "#242424", up: "#767676" },
        dark: { bg: "#161616", text: "#efefef", dim: "#b9b9b9", down: "#f0f0f0", up: "#8a8a8a" }
    }
};

// The colours for a theme and a mode ("system" follows Plasma, "light",
// "dark"). Empty strings mean "use Plasma's colour".
function theme(name, mode, plasmaDark, customDown, customUp) {
    var custom = name === "custom";
    var key = THEMES[name] ? name : "system";
    var chosen = mode === "light" || mode === "dark";
    var colors = key === "system" && !chosen
        ? { bg: "", text: "", dim: "", down: "", up: "" }
        : THEMES[key][chosen ? mode : plasmaDark ? "dark" : "light"];
    return {
        bg: colors.bg,
        text: colors.text,
        dim: colors.dim,
        down: custom ? customDown : colors.down,
        up: custom ? customUp : colors.up
    };
}

function channels(hex) {
    // Takes #rrggbb, or #aarrggbb as QML prints a colour with alpha.
    var h = hex.slice(-6);
    return [0, 2, 4].map(function (i) { return parseInt(h.substr(i, 2), 16); });
}

function luminance(hex) {
    var c = channels(hex).map(function (v) {
        v /= 255;
        return v <= 0.03928 ? v / 12.92 : Math.pow((v + 0.055) / 1.055, 2.4);
    });
    return 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
}

// Whether white text reads better on it than black.
function isDark(color) {
    return contrast("#ffffff", color) > contrast("#000000", color);
}

function contrast(a, b) {
    var x = luminance(a), y = luminance(b);
    return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05);
}

// The colour, moved towards black or white until it reads on the background.
function readable(color, background) {
    var target = isDark(background) ? 255 : 0;
    var from = channels(color);
    var result = color;
    for (var t = 0.1; contrast(result, background) < 3 && t < 1.05; t += 0.1) {
        result = "#" + from.map(function (v) {
            return ("0" + Math.round(v + (target - v) * Math.min(t, 1)).toString(16)).slice(-2);
        }).join("");
    }
    return result;
}

// Whether the panel item puts its two speeds on two rows.
function stacked(style, vertical, height, fontPixels) {
    if (vertical || style === "stacked")
        return true;
    // Two rows need this much panel height to stay readable.
    return style === "auto" && height >= fontPixels * 2.3;
}

function textSize(base, height, rows, scale) {
    var room = height / rows * Math.min(0.72 * Math.max(1, scale), 0.75);
    return Math.max(8, Math.floor(Math.min(base * scale, room)));
}

function fitRows(space, title, row, gap, wanted) {
    var n = Math.floor((space - title - gap) / (row + gap));
    return Math.max(0, Math.min(wanted, n));
}

// Which parts of a desktop column fit in the space left under the graph. A
// part with a height or row count of zero has nothing to show.
function fitSections(space, sizes) {
    var fit = { today: false, plan: false, nowRows: 0, topRows: 0 };
    ["today", "plan"].forEach(function (key) {
        // The limit is not shown in place of a total that did not fit.
        var orphan = key === "plan" && sizes.today > 0 && !fit.today;
        if (!orphan && sizes[key] > 0 && sizes[key] + sizes.gap <= space) {
            fit[key] = true;
            space -= sizes[key] + sizes.gap;
        }
    });
    ["now", "top"].forEach(function (key) {
        var row = sizes[key + "Row"];
        var rows = fitRows(space, sizes.title, row, sizes.gap, sizes[key + "Rows"]);
        fit[key + "Rows"] = rows;
        if (rows > 0)
            space -= sizes.title + sizes.gap + rows * (row + sizes.gap);
    });
    return fit;
}
