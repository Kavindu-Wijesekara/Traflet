// Run with: node --test widget/tests/logic.test.js
const test = require("node:test");
const assert = require("node:assert");
const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");

// logic.js is a QML script library, not a node module.
const source = fs.readFileSync(path.join(__dirname, "../package/contents/code/logic.js"), "utf8");
const logic = {};
vm.runInNewContext(source.replace(/^\.pragma library$/m, ""), logic);
const plain = (value) => JSON.parse(JSON.stringify(value));

test("sizes use decimal units and never print 1000 of a unit", () => {
    const cases = [[0, "0 B"], [999, "999 B"], [1500, "2 KB"], [2500000, "2.5 MB"], [90000000, "90 MB"],
        [999999, "1.0 MB"], [9950000, "10 MB"], [999999999, "1.0 GB"], [3400000000, "3.4 GB"]];
    for (const [n, text] of cases)
        assert.strictEqual(logic.bytes(n), text);
});

test("speeds are sizes per second, and bad input reads as zero", () => {
    assert.strictEqual(logic.speed(1234567.8), "1.2 MB/s");
    assert.strictEqual(logic.speed(999.6), "1 KB/s");
    assert.strictEqual(logic.speed(undefined), "0 B/s");
    assert.strictEqual(logic.speed(-5), "0 B/s");
});

test("status output is parsed, anything else is rejected", () => {
    assert.strictEqual(logic.parseStatus('{"collector":"ok","down":1}\n').down, 1);
    for (const bad of ["", "not json", "[]", "null", "{}"])
        assert.strictEqual(logic.parseStatus(bad), null, bad);
});

test("missing lists become empty", () => {
    const status = logic.parseStatus('{"collector":"stopped"}');
    assert.deepStrictEqual(plain([status.points, status.now, status.today]), [[], [], []]);
    assert.strictEqual(status.plan, null);
});

test("the graph axis has a floor and rounds up", () => {
    assert.strictEqual(logic.axisTop(0), 10000);
    assert.strictEqual(logic.axisTop(10001), 20000);
    assert.strictEqual(logic.axisTop(3100000), 5000000);
    assert.strictEqual(logic.axisTop(5000000), 5000000);
});

test("points are placed by age, newest at the right, older than five minutes dropped", () => {
    const points = [
        { age_ms: 400000, down: 100, up: 0 },
        { age_ms: 300000, down: 0, up: 0 },
        { age_ms: 150000, down: 50, up: 0 },
        { age_ms: 0, down: 100, up: 0 },
    ];
    assert.deepStrictEqual(plain(logic.linePoints(points, "down", 300, 100, 100)),
        [{ x: 0, y: 100 }, { x: 150, y: 50 }, { x: 300, y: 0 }]);
});

test("peak covers both directions", () => {
    assert.strictEqual(logic.peak([{ age_ms: 0, down: 3, up: 9 }, { age_ms: 400000, down: 99, up: 0 }]), 9);
    assert.strictEqual(logic.peak([]), 0);
});

test("plan state", () => {
    assert.strictEqual(logic.planState(null), "none");
    assert.strictEqual(logic.planState({ limit_bytes: null, used: 1, projected: 2 }), "none");
    assert.strictEqual(logic.planState({ limit_bytes: 100, used: 10, projected: 90 }), "ok");
    assert.strictEqual(logic.planState({ limit_bytes: 100, used: 10, projected: 101 }), "warning");
    assert.strictEqual(logic.planState({ limit_bytes: 100, used: 100, projected: 100 }), "over");
});

test("binary units divide by 1024 and never print 1024 of a unit", () => {
    const cases = [[0, "0 B"], [1023, "1023 B"], [1024, "1 KiB"], [1023 * 1024, "1023 KiB"],
        [1048575, "1.0 MiB"], [2.5 * 1048576, "2.5 MiB"], [90 * 1048576, "90 MiB"],
        [1073741823, "1.0 GiB"], [3.4 * 1073741824, "3.4 GiB"]];
    for (const [n, text] of cases)
        assert.strictEqual(logic.bytes(n, true), text);
    assert.strictEqual(logic.speed(1048576, true), "1.0 MiB/s");
});

test("the short form drops the space and the byte unit", () => {
    assert.strictEqual(logic.short(1800000, false), "1.8M");
    assert.strictEqual(logic.short(1.8 * 1048576, true), "1.8M");
    assert.strictEqual(logic.short(12, true), "12");
});

test("binary graph axis steps are round in binary units", () => {
    assert.strictEqual(logic.axisTop(0, true), 10 * 1024);
    assert.strictEqual(logic.axisTop(3 * 1048576, true), 5 * 1048576);
    assert.strictEqual(logic.axisTop(600 * 1024, true), 1048576);
});

const FIXED = ["midnight", "ocean", "forest", "sunset", "mono"];
const none = { bg: "", text: "", dim: "", down: "", up: "" };

test("following Plasma with the default theme overrides nothing", () => {
    for (const dark of [true, false]) {
        assert.deepStrictEqual(plain(logic.theme("system", "system", dark)), none);
        assert.deepStrictEqual(plain(logic.theme("nonsense", "system", dark)), none);
        assert.deepStrictEqual(plain(logic.theme("custom", "system", dark, "#112233", "#445566")),
            { bg: "", text: "", dim: "", down: "#112233", up: "#445566" });
    }
});

test("every palette is readable, light and dark", () => {
    for (const name of ["system", "custom", ...FIXED]) {
        for (const mode of ["light", "dark"]) {
            // The chosen mode wins over Plasma's.
            const t = logic.theme(name, mode, mode !== "dark", "#112233", "#445566");
            assert.strictEqual(logic.isDark(t.bg), mode === "dark", name + " " + mode);
            assert.ok(logic.contrast(t.text, t.bg) >= 7, name + " " + mode + " text");
            assert.ok(logic.contrast(t.dim, t.bg) >= 4.5, name + " " + mode + " secondary text");
            if (name === "custom") {
                assert.deepStrictEqual([t.down, t.up], ["#112233", "#445566"]);
                continue;
            }
            // The app's colours. Default light's upload and mono light's upload
            // are under 4.5, so only the 3:1 minimum for graphics is required.
            assert.ok(logic.contrast(t.down, t.bg) >= 3, name + " " + mode + " down");
            assert.ok(logic.contrast(t.up, t.bg) >= 3, name + " " + mode + " up");
        }
    }
});

test("the palettes are the app's", async () => {
    const { PALETTES } = await import("../../app/src/lib/themes.ts");
    for (const name of ["system", ...FIXED]) {
        for (const mode of ["light", "dark"]) {
            const v = PALETTES[name === "system" ? "default" : name][mode].vars;
            assert.deepStrictEqual(plain(logic.theme(name, mode, false)),
                { bg: v.ground, text: v.ink, dim: v["ink-2"], down: v.down, up: v.up }, name + " " + mode);
        }
    }
});

test("a fixed theme saved earlier follows Plasma's light or dark", () => {
    assert.strictEqual(logic.theme("ocean", "system", true).bg, "#06232b");
    assert.deepStrictEqual(plain(logic.theme("ocean", "system", false)), plain(logic.theme("ocean", "light", true)));
    // An unset or unknown mode is the same as following Plasma.
    assert.deepStrictEqual(plain(logic.theme("ocean", "", true)), plain(logic.theme("ocean", "system", true)));
});

test("theme colours are adjusted to stay readable on the panel", () => {
    assert.strictEqual(logic.readable("#3d95f5", "#202326"), "#3d95f5");
    for (const [fg, bg] of [["#f0f0f0", "#eff0f1"], ["#8a8a8a", "#7f7f7f"], ["#101010", "#202326"]])
        assert.ok(logic.contrast(logic.readable(fg, bg), bg) >= 3, fg + " on " + bg);
});

test("panel rows follow the chosen style, a vertical panel always stacks", () => {
    assert.strictEqual(logic.stacked("auto", false, 30, 10), true);
    assert.strictEqual(logic.stacked("auto", false, 20, 10), false);
    assert.strictEqual(logic.stacked("stacked", false, 20, 10), true);
    assert.strictEqual(logic.stacked("row", false, 60, 10), false);
    assert.strictEqual(logic.stacked("row", true, 60, 10), true);
    assert.strictEqual(logic.stacked("down", false, 60, 10), false);
});

test("panel text follows the scale but stays inside the panel", () => {
    assert.strictEqual(logic.textSize(13, 44, 2, 1), 13);
    assert.strictEqual(logic.textSize(13, 30, 2, 1), 10);
    assert.strictEqual(logic.textSize(13, 44, 2, 0.8), 10);
    assert.strictEqual(logic.textSize(13, 100, 2, 1.5), 19);
    assert.strictEqual(logic.textSize(13, 30, 2, 1.5), 11);
    assert.strictEqual(logic.textSize(13, 10, 2, 1), 8);
});

test("app rows that fit under a title", () => {
    assert.strictEqual(logic.fitRows(100, 20, 25, 4, 5), 2);
    assert.strictEqual(logic.fitRows(1000, 20, 25, 4, 3), 3);
    assert.strictEqual(logic.fitRows(40, 20, 25, 4, 3), 0);
});

test("a desktop column takes sections in order of importance while they fit", () => {
    const sizes = { gap: 4, today: 50, plan: 40, title: 20, nowRow: 20, topRow: 25, nowRows: 2, topRows: 5 };
    assert.deepStrictEqual(plain(logic.fitSections(0, sizes)), { today: false, plan: false, nowRows: 0, topRows: 0 });
    assert.deepStrictEqual(plain(logic.fitSections(60, sizes)), { today: true, plan: false, nowRows: 0, topRows: 0 });
    assert.deepStrictEqual(plain(logic.fitSections(1000, sizes)), { today: true, plan: true, nowRows: 2, topRows: 5 });
    assert.deepStrictEqual(plain(logic.fitSections(200, sizes)), { today: true, plan: true, nowRows: 2, topRows: 0 });
    // The limit does not appear without the total above it.
    assert.deepStrictEqual(plain(logic.fitSections(45, sizes)), { today: false, plan: false, nowRows: 0, topRows: 0 });
    // A section with nothing to show (height or rows of zero) takes no room.
    assert.deepStrictEqual(plain(logic.fitSections(50, Object.assign({}, sizes, { today: 0 }))),
        { today: false, plan: true, nowRows: 0, topRows: 0 });
});
