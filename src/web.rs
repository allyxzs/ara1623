//! Trilingual page for ARA 1623 (EN default, PT, ES).
pub const PAGE: &str = r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1623 — Ecosystem Simulator</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 500px at 12% -10%,#f8717133,transparent),radial-gradient(800px 500px at 110% 110%,#fbbf242b,transparent),#070d16;color:#eef6ff}
.wrap{max-width:1180px;margin:auto;padding:22px}
header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.08);border:1px solid rgba(255,255,255,.16);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#dbeafe;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#f87171,#fbbf24);color:#0b1220}
h1{font-size:clamp(30px,5vw,52px);margin:18px 0 4px}.sub{color:#a9c3d9;max-width:760px;line-height:1.55}
.grid{display:grid;grid-template-columns:minmax(300px,460px) 1fr;gap:18px;margin-top:22px}
@media(max-width:860px){.grid{grid-template-columns:1fr}}
.card{background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.14);border-radius:16px;padding:22px;backdrop-filter:blur(14px);box-shadow:0 24px 60px rgba(0,0,0,.35);min-width:0}
.motif{width:100%;height:auto;display:block}
.wall{position:relative;display:flex;height:230px;border-radius:20px;overflow:hidden;border:1px solid rgba(255,255,255,.25)}
.wall .band{flex:1}.wall .hot{background:linear-gradient(180deg,#ef4444,#f87171)}
.wall .slab{background:repeating-linear-gradient(45deg,#334155 0 14px,#1e293b 14px 28px)}
.wall .cold{background:linear-gradient(180deg,#38bdf8,#1d4ed8)}
.wall .arrows{position:absolute;inset:0;display:flex;align-items:center;justify-content:center;font-size:54px;letter-spacing:38px;color:#fff;text-shadow:0 0 18px #000}
.cellblob{position:relative;height:300px;border-radius:46% 54% 58% 42%/52% 44% 56% 48%;background:radial-gradient(circle at 35% 30%,#f8717155,rgba(255,255,255,.06) 65%);border:3px solid #f87171;overflow:hidden}
.cellblob .org{position:absolute;border-radius:50%;opacity:.92}
.cellblob .nucleus{left:40%;top:36%;width:74px;height:74px;background:#f87171;box-shadow:inset 0 0 0 14px rgba(0,0,0,.25)}
.helix{max-height:320px}
.big{font-size:clamp(44px,7vw,68px);font-weight:800;line-height:1.05;overflow-wrap:anywhere}
.unit{color:#f87171;font-size:24px;font-weight:700}
.kpis{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:14px}
.kpi{background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.12);border-radius:20px;padding:16px;min-width:0}
.kpi b{font-size:clamp(24px,4vw,34px);display:block;overflow-wrap:anywhere}
.kpi span{color:#a9c3d9;font-size:13px;text-transform:uppercase;letter-spacing:.06em}
.row{display:flex;flex-wrap:wrap;gap:8px 14px;justify-content:space-between;padding:12px 16px;border-radius:16px;background:rgba(255,255,255,.06);margin-top:10px;border-left:6px solid #f87171}
.row .note{color:#a9c3d9;flex-basis:100%}
textarea{width:100%;min-height:120px;border-radius:16px;border:1px solid rgba(255,255,255,.2);background:#050b13;color:#eef6ff;padding:14px;font-family:monospace}
.btn{border:0;border-radius:999px;padding:12px 24px;font-weight:800;background:linear-gradient(90deg,#f87171,#fbbf24);color:#0b1220;cursor:pointer;margin-top:12px}
.note{color:#93aec4;font-size:14px;line-height:1.55;margin-top:16px}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1623</strong></div>
<nav class="pill" aria-label="Language"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<div class="grid">
<section class="card"><h2 data-i18n="hero"></h2><svg class="motif" viewBox="0 0 640 240" role="img"><line x1="110" y1="180" x2="320" y2="90" stroke='#e8f6ff' stroke-width="4" opacity=".5"/><line x1="320" y1="90" x2="530" y2="180" stroke='#e8f6ff' stroke-width="4" opacity=".5"/><line x1="110" y1="180" x2="320" y2="195" stroke='#e8f6ff' stroke-width="4" opacity=".5"/><line x1="530" y1="180" x2="320" y2="195" stroke='#e8f6ff' stroke-width="4" opacity=".5"/><line x1="320" y1="90" x2="320" y2="195" stroke='#e8f6ff' stroke-width="4" opacity=".5"/><circle cx="110" cy="180" r="34" fill='#4ade80' opacity=".9"/><circle cx="320" cy="90" r="44" fill='#f87171' opacity=".9"/><circle cx="530" cy="180" r="36" fill='#fbbf24' opacity=".9"/><circle cx="320" cy="195" r="24" fill='#facc15' opacity=".9"/></svg>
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
const I18N={"en": {"title": "Ecosystem Simulator", "subtitle": "Predators chase prey, prey outrun predators — watch the Lotka-Volterra cycles breathe.", "hero": "Food web nodes", "headline": "Final prey population", "indicators": "Indicators", "details": "Details", "try": "Try your own input", "tryhint": "Paste JSON with prey0, predator0, alpha, beta, delta, gamma, years and analyze locally.", "analyze": "Analyze", "limits": "Honest limits: A two-species toy model: no carrying capacity, seasons, migration, disease or evolution, and populations are continuous, not individual animals. Use it to build intuition about cycles, not to manage a real reserve or fishery.", "ok": "Analysis updated.", "err": "Invalid JSON or input values.", "m1": "Final prey", "m2": "Final predators", "m3": "Peak prey", "m4": "Peak predators", "r1": "Prey, year 0", "r2": "Prey, quarter way", "r3": "Prey, halfway", "r4": "Prey, three quarters", "r5": "Prey, final year"}, "pt": {"title": "Simulador de Ecossistema", "subtitle": "Predadores caçam presas, presas fogem de predadores — veja os ciclos de Lotka-Volterra respirarem.", "hero": "Nós da teia alimentar", "headline": "População final de presas", "indicators": "Indicadores", "details": "Detalhes", "try": "Teste sua própria entrada", "tryhint": "Cole JSON com prey0, predator0, alpha, beta, delta, gamma, years e analise localmente.", "analyze": "Analisar", "limits": "Limites honestos: Modelo de brinquedo com duas espécies: sem capacidade de suporte, estações, migração, doença ou evolução, e populações contínuas, não animais individuais. Use para intuição sobre ciclos, não para gerir reserva ou pesca reais.", "ok": "Análise atualizada.", "err": "JSON ou valores de entrada inválidos.", "m1": "Presas finais", "m2": "Predadores finais", "m3": "Pico de presas", "m4": "Pico de predadores", "r1": "Presas, ano 0", "r2": "Presas, um quarto", "r3": "Presas, metade", "r4": "Presas, três quartos", "r5": "Presas, ano final"}, "es": {"title": "Simulador de Ecosistema", "subtitle": "Los depredadores cazan presas, las presas huyen: mira respirar los ciclos de Lotka-Volterra.", "hero": "Nodos de la red alimentaria", "headline": "Población final de presas", "indicators": "Indicadores", "details": "Detalles", "try": "Prueba tu propia entrada", "tryhint": "Pega JSON con prey0, predator0, alpha, beta, delta, gamma, years y analiza localmente.", "analyze": "Analizar", "limits": "Límites honestos: Modelo de juguete con dos especies: sin capacidad de carga, estaciones, migración, enfermedad ni evolución, y poblaciones continuas, no animales individuales. Úsalo para intuición sobre ciclos, no para gestionar una reserva o pesquería real.", "ok": "Análisis actualizado.", "err": "JSON o valores de entrada no válidos.", "m1": "Presas finales", "m2": "Depredadores finales", "m3": "Pico de presas", "m4": "Pico de depredadores", "r1": "Presas, año 0", "r2": "Presas, un cuarto", "r3": "Presas, mitad", "r4": "Presas, tres cuartos", "r5": "Presas, año final"}};
let lang=localStorage.getItem("ara1623-lang")||"en"; if(!I18N[lang])lang="en";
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
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1623-lang",lang);apply();});
document.getElementById("run").onclick=async()=>{try{const r=await fetch("/api/analyze",{method:"POST",headers:{"Content-Type":"application/json"},body:document.getElementById("input").value});
 if(!r.ok)throw 0; data=await r.json(); render(); document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;apply();});
document.getElementById("input").value=JSON.stringify({"prey0": 40, "predator0": 9, "alpha": 0.8, "beta": 0.04, "delta": 0.02, "gamma": 0.6, "years": 12},null,2);
apply();
</script></body></html>"#;
pub fn label<'a>(lang: &str, id: &'a str) -> &'a str {
    match (lang, id) {
        ("en", "m1") => "Final prey",
        ("en", "m2") => "Final predators",
        ("en", "m3") => "Peak prey",
        ("en", "m4") => "Peak predators",
        ("en", "r1") => "Prey, year 0",
        ("en", "r2") => "Prey, quarter way",
        ("en", "r3") => "Prey, halfway",
        ("en", "r4") => "Prey, three quarters",
        ("en", "r5") => "Prey, final year",
        ("pt", "m1") => "Presas finais",
        ("pt", "m2") => "Predadores finais",
        ("pt", "m3") => "Pico de presas",
        ("pt", "m4") => "Pico de predadores",
        ("pt", "r1") => "Presas, ano 0",
        ("pt", "r2") => "Presas, um quarto",
        ("pt", "r3") => "Presas, metade",
        ("pt", "r4") => "Presas, três quartos",
        ("pt", "r5") => "Presas, ano final",
        ("es", "m1") => "Presas finales",
        ("es", "m2") => "Depredadores finales",
        ("es", "m3") => "Pico de presas",
        ("es", "m4") => "Pico de depredadores",
        ("es", "r1") => "Presas, año 0",
        ("es", "r2") => "Presas, un cuarto",
        ("es", "r3") => "Presas, mitad",
        ("es", "r4") => "Presas, tres cuartos",
        ("es", "r5") => "Presas, año final",
        _ => id,
    }
}
