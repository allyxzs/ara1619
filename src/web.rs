//! Trilingual page for ARA 1619 (EN default, PT, ES).
pub const PAGE: &str = r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1619 — Energy Forms Converter</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 500px at 12% -10%,#38bdf833,transparent),radial-gradient(800px 500px at 110% 110%,#a78bfa2b,transparent),#070d16;color:#eef6ff}
.wrap{max-width:1180px;margin:auto;padding:22px}
header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.08);border:1px solid rgba(255,255,255,.16);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#dbeafe;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#38bdf8,#a78bfa);color:#0b1220}
h1{font-size:clamp(30px,5vw,52px);margin:18px 0 4px}.sub{color:#a9c3d9;max-width:760px;line-height:1.55}
.grid{display:grid;grid-template-columns:1fr;gap:18px;margin-top:22px}
@media(max-width:860px){.grid{grid-template-columns:1fr}}
.card{background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.14);border-radius:30px;padding:22px;backdrop-filter:blur(14px);box-shadow:0 24px 60px rgba(0,0,0,.35);min-width:0}
.motif{width:100%;height:auto;display:block}
.wall{position:relative;display:flex;height:230px;border-radius:20px;overflow:hidden;border:1px solid rgba(255,255,255,.25)}
.wall .band{flex:1}.wall .hot{background:linear-gradient(180deg,#ef4444,#38bdf8)}
.wall .slab{background:repeating-linear-gradient(45deg,#334155 0 14px,#1e293b 14px 28px)}
.wall .cold{background:linear-gradient(180deg,#38bdf8,#1d4ed8)}
.wall .arrows{position:absolute;inset:0;display:flex;align-items:center;justify-content:center;font-size:54px;letter-spacing:38px;color:#fff;text-shadow:0 0 18px #000}
.cellblob{position:relative;height:300px;border-radius:46% 54% 58% 42%/52% 44% 56% 48%;background:radial-gradient(circle at 35% 30%,#38bdf855,rgba(255,255,255,.06) 65%);border:3px solid #38bdf8;overflow:hidden}
.cellblob .org{position:absolute;border-radius:50%;opacity:.92}
.cellblob .nucleus{left:40%;top:36%;width:74px;height:74px;background:#38bdf8;box-shadow:inset 0 0 0 14px rgba(0,0,0,.25)}
.helix{max-height:320px}
.big{font-size:clamp(44px,7vw,68px);font-weight:800;line-height:1.05;overflow-wrap:anywhere}
.unit{color:#38bdf8;font-size:24px;font-weight:700}
.kpis{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:14px}
.kpi{background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.12);border-radius:20px;padding:16px;min-width:0}
.kpi b{font-size:clamp(24px,4vw,34px);display:block;overflow-wrap:anywhere}
.kpi span{color:#a9c3d9;font-size:13px;text-transform:uppercase;letter-spacing:.06em}
.row{display:flex;flex-wrap:wrap;gap:8px 14px;justify-content:space-between;padding:12px 16px;border-radius:16px;background:rgba(255,255,255,.06);margin-top:10px;border-left:6px solid #38bdf8}
.row .note{color:#a9c3d9;flex-basis:100%}
textarea{width:100%;min-height:120px;border-radius:16px;border:1px solid rgba(255,255,255,.2);background:#050b13;color:#eef6ff;padding:14px;font-family:monospace}
.btn{border:0;border-radius:999px;padding:12px 24px;font-weight:800;background:linear-gradient(90deg,#38bdf8,#a78bfa);color:#0b1220;cursor:pointer;margin-top:12px}
.note{color:#93aec4;font-size:14px;line-height:1.55;margin-top:16px}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1619</strong></div>
<nav class="pill" aria-label="Language"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<div class="grid">
<section class="card"><h2 data-i18n="hero"></h2><svg class="motif" viewBox="0 0 640 220" role="img"><path d="M10 30 C220 30 420 45 630 45 L630 145 C420 145 220 130 10 130 Z" fill='#38bdf8' opacity=".85"/><path d="M10 140 C220 140 420 175 630 175 L630 205 C420 205 220 170 10 170 Z" fill='#a78bfa' opacity=".8"/><rect x="6" y="24" width="14" height="152" rx="7" fill='#e8f6ff'/><rect x="620" y="39" width="14" height="112" rx="7" fill='#e8f6ff'/><rect x="620" y="169" width="14" height="42" rx="7" fill='#e8f6ff'/></svg>
<p class="note" data-i18n="headline"></p>
<div class="big"><span id="headline">–</span> <span class="unit" id="headline-unit"></span></div></section>
<section class="card"><h2 data-i18n="indicators"></h2><div class="kpis" id="kpis"></div>
<h2 data-i18n="details"></h2><div id="rows"></div></section>
</div>
<section class="card" style="margin-top:18px"><h2 data-i18n="try"></h2><p class="note" data-i18n="tryhint"></p>
<textarea id="input"></textarea><br><button class="btn" id="run" data-i18n="analyze"></button>
<p id="msg" class="note"></p></section>
<p class="note" data-i18n="limits"></p>
</div>
<script>
const I18N={"en": {"title": "Energy Forms Converter", "subtitle": "One energy budget, every unit — and an honest ribbon for what efficiency loses.", "hero": "Energy flow ribbons", "headline": "Useful energy", "indicators": "Indicators", "details": "Details", "try": "Try your own input", "tryhint": "Paste JSON with input_kwh, efficiency_percent (0-100), hours and analyze locally.", "analyze": "Analyze", "limits": "Honest limits: Unit conversions are exact; the efficiency split is only as good as the efficiency you supply. It does not model part-load curves, standby draw or tariff rules, and it is not an energy audit.", "ok": "Analysis updated.", "err": "Invalid JSON or input values.", "m1": "Useful energy", "m2": "Losses", "m3": "Average useful power", "m4": "Efficiency", "r1": "Useful energy", "r2": "Useful energy", "r3": "Useful energy", "r4": "Useful energy", "r5": "Input energy"}, "pt": {"title": "Conversor de Formas de Energia", "subtitle": "Um orçamento de energia, todas as unidades — e uma fita honesta para o que a eficiência perde.", "hero": "Fitas de fluxo de energia", "headline": "Energia útil", "indicators": "Indicadores", "details": "Detalhes", "try": "Teste sua própria entrada", "tryhint": "Cole JSON com input_kwh, efficiency_percent (0-100), hours e analise localmente.", "analyze": "Analisar", "limits": "Limites honestos: As conversões de unidade são exatas; a divisão por eficiência vale o que vale a eficiência que você informa. Não modela curvas de carga parcial, consumo em espera nem regras tarifárias, e não é uma auditoria energética.", "ok": "Análise atualizada.", "err": "JSON ou valores de entrada inválidos.", "m1": "Energia útil", "m2": "Perdas", "m3": "Potência útil média", "m4": "Eficiência", "r1": "Energia útil", "r2": "Energia útil", "r3": "Energia útil", "r4": "Energia útil", "r5": "Energia de entrada"}, "es": {"title": "Conversor de Formas de Energía", "subtitle": "Un presupuesto de energía, todas las unidades, y una cinta honesta para lo que pierde la eficiencia.", "hero": "Cintas de flujo de energía", "headline": "Energía útil", "indicators": "Indicadores", "details": "Detalles", "try": "Prueba tu propia entrada", "tryhint": "Pega JSON con input_kwh, efficiency_percent (0-100), hours y analiza localmente.", "analyze": "Analizar", "limits": "Límites honestos: Las conversiones de unidades son exactas; la división por eficiencia vale lo que vale la eficiencia que aportas. No modela curvas de carga parcial, consumo en espera ni reglas tarifarias, y no es una auditoría energética.", "ok": "Análisis actualizado.", "err": "JSON o valores de entrada no válidos.", "m1": "Energía útil", "m2": "Pérdidas", "m3": "Potencia útil media", "m4": "Eficiencia", "r1": "Energía útil", "r2": "Energía útil", "r3": "Energía útil", "r4": "Energía útil", "r5": "Energía de entrada"}};
let lang=localStorage.getItem("ara1619-lang")||"en"; if(!I18N[lang])lang="en";
let data=null;
function fmt(v){if(typeof v!=="number")return String(v);
 return v.toLocaleString(lang==="pt"?"pt-BR":lang,{maximumFractionDigits:2});}
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]||e.dataset.i18n);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 if(data)render();}
function render(){const t=I18N[lang];
 document.getElementById("headline").textContent=fmt(data.headline);
 document.getElementById("headline-unit").textContent=data.headline_unit||"";
 document.getElementById("kpis").innerHTML=data.metrics.map(m=>
  '<div class="kpi"><span>'+(t[m.id]||m.id)+'</span><b>'+fmt(m.value)+' <small>'+(m.unit||"")+'</small></b></div>').join("");
 document.getElementById("rows").innerHTML=data.rows.map(r=>
  '<div class="row"><strong>'+(t[r.id]||r.id)+'</strong><span>'+(r.value_key?(t[r.value_key]||r.value):fmt(r.value))+' '+(r.unit||"")+'</span>'+
  (r.note_id?'<span class="note">'+(t[r.note_id]||"")+'</span>':"")+'</div>').join("");}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1619-lang",lang);apply();});
document.getElementById("run").onclick=async()=>{try{const r=await fetch("/api/analyze",{method:"POST",headers:{"Content-Type":"application/json"},body:document.getElementById("input").value});
 if(!r.ok)throw 0; data=await r.json(); render(); document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;apply();});
document.getElementById("input").value=JSON.stringify({"input_kwh": 250, "efficiency_percent": 82, "hours": 10},null,2);
apply();
</script></body></html>"#;
pub fn label<'a>(lang: &str, id: &'a str) -> &'a str {
    match (lang, id) {
        ("en", "m1") => "Useful energy",
        ("en", "m2") => "Losses",
        ("en", "m3") => "Average useful power",
        ("en", "m4") => "Efficiency",
        ("en", "r1") => "Useful energy",
        ("en", "r2") => "Useful energy",
        ("en", "r3") => "Useful energy",
        ("en", "r4") => "Useful energy",
        ("en", "r5") => "Input energy",
        ("pt", "m1") => "Energia útil",
        ("pt", "m2") => "Perdas",
        ("pt", "m3") => "Potência útil média",
        ("pt", "m4") => "Eficiência",
        ("pt", "r1") => "Energia útil",
        ("pt", "r2") => "Energia útil",
        ("pt", "r3") => "Energia útil",
        ("pt", "r4") => "Energia útil",
        ("pt", "r5") => "Energia de entrada",
        ("es", "m1") => "Energía útil",
        ("es", "m2") => "Pérdidas",
        ("es", "m3") => "Potencia útil media",
        ("es", "m4") => "Eficiencia",
        ("es", "r1") => "Energía útil",
        ("es", "r2") => "Energía útil",
        ("es", "r3") => "Energía útil",
        ("es", "r4") => "Energía útil",
        ("es", "r5") => "Energía de entrada",
        _ => id,
    }
}
