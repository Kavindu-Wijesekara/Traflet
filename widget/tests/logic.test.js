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
