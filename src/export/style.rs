pub(super) const HTML_STYLE: &str = r#"
:root { color-scheme: dark; }
* { box-sizing: border-box; }
body { margin: 0; padding: 32px 28px 48px; background: #0f1319; color: #e8edf4;
  font-family: "Segoe UI", -apple-system, "PingFang SC", "Microsoft YaHei", sans-serif; }
header { margin-bottom: 22px; }
.brand { letter-spacing: .22em; font-size: 11px; color: #8fa1b6; font-weight: 600; }
h1 { margin: 8px 0 6px; font-size: 26px; font-weight: 600; word-break: break-all; }
.sub, .note { margin: 0; color: #93a3b7; font-size: 13px; }
.note { margin-top: 6px; color: #d3a85f; }
.stats { display: grid; grid-template-columns: repeat(auto-fit, minmax(180px, 1fr)); gap: 10px; margin: 18px 0 26px; }
.stat { background: #171e27; border: 1px solid #26303c; border-radius: 8px; padding: 12px 14px; }
.stat span { display: block; color: #8fa1b6; font-size: 11px; letter-spacing: .08em; text-transform: uppercase; }
.stat strong { display: block; margin-top: 4px; font-size: 18px; font-weight: 600; }
h2 { font-size: 15px; font-weight: 600; color: #c9d5e3; margin: 26px 0 10px; }
.chart { border: 1px solid #26303c; border-radius: 8px; overflow: hidden; background: #11161d; }
.chart svg { display: block; width: 100%; height: auto; }
.chart rect { transition: filter .12s ease; }
.chart g:hover > rect { filter: brightness(1.18); }
.legend-row { display: flex; flex-wrap: wrap; gap: 14px; font-size: 12px; color: #a9b7c8; margin-top: 10px; }
.legend-row span { display: inline-flex; align-items: center; gap: 6px; }
.legend-row i { width: 10px; height: 10px; border-radius: 2px; display: inline-block; }
table { width: 100%; border-collapse: collapse; font-size: 12.5px; background: #151c25; border: 1px solid #26303c; border-radius: 8px; overflow: hidden; }
th, td { text-align: left; padding: 8px 12px; border-bottom: 1px solid #222c38; }
th { color: #8fa1b6; font-weight: 600; font-size: 11px; letter-spacing: .08em; text-transform: uppercase; }
tr:last-child td { border-bottom: 0; }
td:first-child { word-break: break-all; }
td:nth-child(2), td:nth-child(3) { white-space: nowrap; color: #b9c4d1; }
footer { margin-top: 34px; color: #74849a; font-size: 12px; }
"#;
