//! Quiet triage console tokens from docs/project-radar/DESIGN_SYSTEM.md
//! (renderkit DARK): graphite chrome, one amber accent, no gradients.

pub const CSS: &str = r#"
:root{--bg:#111213;--surface:#17181A;--raised:#1E1F22;--border:#2A2B2E;
--text:#E8E7E3;--secondary:#B0AFAA;--muted:#7A7974;--accent:#E0A43A;
--accent-ink:#1A1406;--good:#6DAE7F;--bad:#D9665B;--info:#8FA3B8}
*{box-sizing:border-box}body{margin:0;background:var(--bg);color:var(--text);
font-family:'Noto Sans',system-ui,sans-serif;font-size:14px}
.shell{display:flex;min-height:100vh}
.sidebar{width:248px;flex:0 0 248px;background:var(--surface);
border-right:1px solid var(--border);padding:20px 12px;display:flex;
flex-direction:column;gap:4px}
.brand{font-size:16px;font-weight:600;padding:4px 12px 16px}
.brand .scope{color:var(--accent);font-family:'JetBrains Mono',monospace}
.nav-item{display:block;width:100%;text-align:left;background:none;border:0;
color:var(--secondary);font:inherit;padding:8px 12px;border-radius:8px;
cursor:pointer;border-left:2px solid transparent}
.nav-item:hover{background:var(--raised);color:var(--text)}
.nav-item.active{background:var(--raised);color:var(--text);
border-left:2px solid var(--accent)}
.side-foot{margin-top:auto;padding:12px;color:var(--muted);
font-family:'JetBrains Mono',monospace;font-size:12px}
.main{flex:1;padding:0 32px 32px;min-width:0}
.header{height:64px;border-bottom:1px solid var(--border);display:flex;
flex-direction:column;justify-content:center;margin:0 -32px;padding:0 32px}
.header h1{font-size:20px;margin:0;font-weight:600}
.header p{margin:2px 0 0;color:var(--secondary);font-size:13px}
.banner{margin:20px 0 0;padding:10px 14px;border:1px solid var(--border);
border-radius:8px;background:var(--surface);color:var(--secondary);
font-family:'JetBrains Mono',monospace;font-size:12px}
.banner.error{color:var(--bad)}
.stats{display:grid;grid-template-columns:repeat(auto-fit,minmax(160px,1fr));
gap:16px;margin-top:20px}
.panel{background:var(--surface);border:1px solid var(--border);
border-radius:16px;padding:20px;margin-top:20px}
.panel h2{font-size:14px;font-weight:500;margin:0 0 12px}
.stat-label{font-size:12px;color:var(--muted)}
.stat-value{font-size:24px;font-weight:500;margin-top:4px;
font-family:'JetBrains Mono',monospace}
.row{display:flex;align-items:center;gap:16px;padding:12px 0;
border-top:1px solid var(--border)}
.row:first-of-type{border-top:0}
.row-main{flex:1;min-width:0}.row-title{font-size:14px}
.row-meta{color:var(--secondary);font-size:13px;margin-top:2px}
.row-status{color:var(--muted);font-size:12px;
font-family:'JetBrains Mono',monospace;white-space:nowrap}
.score{font-family:'JetBrains Mono',monospace;font-size:13px;color:var(--muted);
border:1px solid var(--border);border-radius:999px;padding:2px 10px}
.score-high{color:var(--accent);border-color:var(--accent)}
.empty{color:var(--muted);font-size:13px;padding:8px 0}
.btn{background:var(--accent);color:var(--accent-ink);border:0;
border-radius:8px;padding:8px 16px;font:inherit;font-weight:600;cursor:pointer}
.btn[disabled]{opacity:.45;cursor:not-allowed}
@media(max-width:760px){.sidebar{width:64px;flex-basis:64px}
.nav-item{font-size:0}.brand{font-size:0}.side-foot{display:none}}
"#;
