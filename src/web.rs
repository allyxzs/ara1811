//! Trilingual curb-lane page (EN default, PT, ES). Every UI string comes
//! from the embedded i18n JSON; preference saved in localStorage.
pub const PAGE: &str = r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 1811 · Airport Transfer Planner</title>
<style>
*{box-sizing:border-box}body{margin:0;background:radial-gradient(900px 500px at 88% -10%,#0d3a34 0,transparent 60%),radial-gradient(720px 440px at -12% 34%,#092b27 0,transparent 55%),#061613;color:#ecfdf9;font-family:system-ui,-apple-system,"Segoe UI",sans-serif}
.wrap{max-width:1180px;margin:0 auto;padding:22px 18px 42px}
header{display:flex;flex-wrap:wrap;gap:16px;align-items:flex-start;justify-content:space-between}
.brand{min-width:min(100%,340px);flex:1}
h1{margin:0;font-size:clamp(27px,5vw,43px);letter-spacing:-.02em}h1 .n{color:#2dd4bf}
.sub{color:#a7d8d2;max-width:640px;margin:7px 0 0;line-height:1.5}
.pill{display:inline-block;margin-top:11px;padding:4px 13px;border:1px solid #1d4a44;border-radius:999px;color:#2dd4bf;font-size:12.5px;background:rgba(13,42,38,.72)}
.langs{display:flex;gap:6px;background:rgba(13,42,38,.72);border:1px solid #1d4a44;border-radius:999px;padding:5px;backdrop-filter:blur(8px)}
.langs button{border:0;background:transparent;color:#a7d8d2;padding:7px 16px;border-radius:999px;font-weight:700;cursor:pointer;font-size:14px}
.langs button.on{background:#2dd4bf;color:#04211d}
.stats{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,195px),1fr));gap:14px;margin:24px 0 6px}
.stat{background:rgba(13,42,38,.72);border:1px solid #1d4a44;border-radius:20px;padding:16px 18px;backdrop-filter:blur(8px)}
.stat .v{font-size:clamp(26px,4vw,38px);font-weight:850;color:#2dd4bf;line-height:1.05;overflow-wrap:anywhere}
.stat .k{color:#a7d8d2;font-size:13px;margin-top:6px}
h2{font-size:20px;margin:28px 0 12px}
.panel{background:rgba(13,42,38,.72);border:1px solid #1d4a44;border-radius:20px;padding:18px;backdrop-filter:blur(8px)}
form{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,165px),1fr));gap:12px}
label{font-size:13px;color:#a7d8d2;display:flex;flex-direction:column;gap:5px}
input,select{background:#0a211d;border:1px solid #1d4a44;border-radius:12px;color:#ecfdf9;padding:10px 12px;font-size:15px;width:100%}
.check{flex-direction:row;align-items:center;gap:9px;padding-top:24px}.check input{width:auto}
.btn{background:#2dd4bf;color:#04211d;border:0;border-radius:999px;padding:11px 22px;font-weight:800;cursor:pointer;font-size:15px}
.btn.ghost{background:transparent;color:#2dd4bf;border:1px solid #2dd4bf}
#result{margin-top:14px;white-space:pre-wrap;line-height:1.6}
.muted{color:#a7d8d2}footer{margin-top:30px;color:#a7d8d2;font-size:13px;line-height:1.65}
.badge{display:inline-block;padding:3px 11px;border-radius:999px;font-size:12px;font-weight:750;border:1px solid #1d4a44}
.meter{height:8px;border-radius:99px;background:rgba(255,255,255,.09);overflow:hidden}
.meter i{display:block;height:100%;border-radius:99px;background:linear-gradient(90deg,#0d9488,#2dd4bf)}
ul.rec{margin:8px 0;padding-left:20px;line-height:1.65}

.lanes{display:flex;flex-direction:column;gap:12px}
.lane{position:relative;background:linear-gradient(90deg,rgba(45,212,191,.14),rgba(255,255,255,.03));border:1px solid #1d4a44;border-radius:18px;padding:14px 18px 20px;backdrop-filter:blur(8px);overflow:hidden}
.lane:after{content:"";position:absolute;left:18px;right:18px;bottom:9px;height:3px;background:repeating-linear-gradient(90deg,rgba(249,250,251,.75) 0 22px,transparent 22px 40px);border-radius:2px}
.lane.infeasible{opacity:.55;border-style:dashed}
.lane .top{display:flex;flex-wrap:wrap;gap:8px 14px;align-items:center;justify-content:space-between}
.lane .mode{font-size:18px;font-weight:780;overflow-wrap:anywhere}
.lane .rank{display:inline-block;background:#2dd4bf;color:#04211d;border-radius:999px;padding:2px 11px;font-weight:850;font-size:12.5px;margin-right:9px}
.lane.infeasible .rank{background:#374151;color:#f9fafb}
.lane .meta{color:#a7d8d2;font-size:13.5px;margin-top:5px;line-height:1.65}
.lane .track{position:relative;height:30px;margin-top:8px}
.lane .vehicle{position:absolute;top:0;transform:translateX(-50%);background:#2dd4bf;color:#04211d;font-weight:850;font-size:12.5px;border-radius:999px;padding:5px 13px;white-space:nowrap;box-shadow:0 0 16px rgba(45,212,191,.45)}
.lane.infeasible .vehicle{background:#4b5563;color:#f9fafb;box-shadow:none}
.lane .meter{margin-top:4px}

</style>
</head>
<body>
<div class="wrap">
<header>
  <div class="brand">
    <h1><span class="n">ARA 1811</span> · <span data-i18n="title"></span></h1>
    <p class="sub" data-i18n="subtitle"></p>
    <span class="pill" data-i18n="pill"></span>
  </div>
  <nav class="langs" aria-label="Language">
    <button type="button" data-lang="en">EN</button>
    <button type="button" data-lang="pt">PT</button>
    <button type="button" data-lang="es">ES</button>
  </nav>
</header>
<section class="stats" id="stats"></section>
<h2 data-i18n="heroTitle"></h2>
<div id="hero"><p class="muted" data-i18n="loading"></p></div>
<p><button class="btn ghost" id="reload" type="button" data-i18n="loadDemo"></button></p>
<h2 data-i18n="notesTitle"></h2>
<div class="panel" id="notes"></div>
<h2 data-i18n="formTitle"></h2>
<div class="panel">
  <p class="muted" data-i18n="formHint"></p>
  <form id="form">
    <label><span data-i18n="fPassengers"></span><input id="f-pax" type="number" step="any" value="2"></label>
    <label><span data-i18n="fBags"></span><input id="f-bags" type="number" step="any" value="3"></label>
    <label><span data-i18n="fBudget"></span><input id="f-budget" type="number" step="any" value="60"></label>
    <label><span data-i18n="fAvailable"></span><input id="f-available" type="number" step="any" value="150"></label>
    <label><span data-i18n="fBuffer"></span><input id="f-buffer" type="number" step="any" value="30"></label>
    <label><span>&nbsp;</span><button class="btn" type="submit" data-i18n="run"></button></label>
  </form>
  <div id="result" aria-live="polite"></div>
</div>
<footer><p data-i18n="limits"></p><p data-i18n="footer"></p></footer>
</div>
<script id="i18n-data" type="application/json">{"en": {"title": "Airport Transfer Planner", "subtitle": "Terminal curb lanes ranked for your trip: time, cost, luggage and reliability — compared on your machine only.", "pill": "Terminal curb lanes · local only", "heroTitle": "Curb lanes, ranked", "notesTitle": "Transfer notes", "formTitle": "Compare with your needs", "formHint": "Change passengers, bags, budget and time available; the demo options are re-ranked locally, nothing leaves this machine.", "loadDemo": "Reload demo options", "loading": "Loading demo options…", "run": "Compare transfers", "result": "Result", "error": "Could not compare. Check the values and try again.", "limits": "Honest limits: this planner ranks options and prices you provide with a simple weighted score. It has no live traffic, timetables, surge pricing or availability, and it does not replace the airport, carrier or operator guidance — confirm pickup points and times before you travel. Demo options are fictional.", "footer": "ARA 1811 · runs only on 127.0.0.1 · no account, no telemetry, no external network.", "feasible": "Feasible options", "best": "Best overall", "cheapest": "Cheapest feasible", "fastest": "Fastest feasible", "minutes": "min", "cost": "cost", "score": "score", "reliability": "reliability", "doorToDoor": "door to door", "capacity": "capacity", "bags": "bags", "passengers": "passengers", "notFeasible": "not feasible", "warnings": "Warnings", "noWarnings": "No warnings: every option fits your needs.", "recs": "Recommendations", "fPassengers": "Passengers", "fBags": "Bags", "fBudget": "Budget (total)", "fAvailable": "Minutes available", "fBuffer": "Safety buffer (minutes)", "issue_too_small": "too small", "issue_too_slow": "too slow", "issue_over_budget": "over budget", "warn_no_feasible": "No option fits — relax budget, time or luggage.", "warn_some_infeasible": "Some options do not fit your needs.", "warn_tight_time": "The best option leaves little spare time.", "rec_book_ahead": "Book the chosen transfer ahead when possible.", "rec_confirm_pickup": "Confirm the exact pickup point at the terminal curb.", "rec_keep_buffer": "Keep the safety buffer for queues and traffic.", "rec_split_group": "Consider splitting the group or bags across two vehicles.", "rec_raise_budget": "Raising the budget or leaving earlier unlocks more options."}, "pt": {"title": "Planejador de Traslado do Aeroporto", "subtitle": "Faixas do meio-fio do terminal ranqueadas para sua viagem: tempo, custo, bagagem e confiabilidade — comparadas só na sua máquina.", "pill": "Faixas do meio-fio do terminal · só local", "heroTitle": "Faixas do meio-fio, ranqueadas", "notesTitle": "Notas do traslado", "formTitle": "Compare com suas necessidades", "formHint": "Altere passageiros, malas, orçamento e tempo disponível; as opções da demo são reranqueadas localmente, nada sai desta máquina.", "loadDemo": "Recarregar opções da demo", "loading": "Carregando opções da demo…", "run": "Comparar traslados", "result": "Resultado", "error": "Não foi possível comparar. Confira os valores e tente de novo.", "limits": "Limites honestos: este planejador ranqueia opções e preços que você fornece com uma pontuação ponderada simples. Não tem trânsito ao vivo, horários, preço dinâmico nem disponibilidade, e não substitui a orientação do aeroporto, da companhia ou do operador — confirme pontos de embarque e horários antes de viajar. As opções da demo são fictícias.", "footer": "ARA 1811 · roda só em 127.0.0.1 · sem conta, sem telemetria, sem rede externa.", "feasible": "Opções viáveis", "best": "Melhor geral", "cheapest": "Viável mais barata", "fastest": "Viável mais rápida", "minutes": "min", "cost": "custo", "score": "pontos", "reliability": "confiabilidade", "doorToDoor": "porta a porta", "capacity": "capacidade", "bags": "malas", "passengers": "passageiros", "notFeasible": "inviável", "warnings": "Alertas", "noWarnings": "Sem alertas: toda opção cabe nas suas necessidades.", "recs": "Recomendações", "fPassengers": "Passageiros", "fBags": "Malas", "fBudget": "Orçamento (total)", "fAvailable": "Minutos disponíveis", "fBuffer": "Folga de segurança (minutos)", "issue_too_small": "pequeno demais", "issue_too_slow": "lento demais", "issue_over_budget": "acima do orçamento", "warn_no_feasible": "Nenhuma opção cabe — relaxe orçamento, tempo ou bagagem.", "warn_some_infeasible": "Algumas opções não cabem nas suas necessidades.", "warn_tight_time": "A melhor opção deixa pouca folga de tempo.", "rec_book_ahead": "Reserve o traslado escolhido com antecedência quando possível.", "rec_confirm_pickup": "Confirme o ponto exato de embarque no meio-fio do terminal.", "rec_keep_buffer": "Mantenha a folga de segurança para filas e trânsito.", "rec_split_group": "Considere dividir o grupo ou as malas em dois veículos.", "rec_raise_budget": "Aumentar o orçamento ou sair mais cedo libera mais opções."}, "es": {"title": "Planificador de Traslado del Aeropuerto", "subtitle": "Carriles de la acera de la terminal ordenados para tu viaje: tiempo, costo, equipaje y fiabilidad — comparados solo en tu máquina.", "pill": "Carriles de la acera de la terminal · solo local", "heroTitle": "Carriles de la acera, ordenados", "notesTitle": "Notas del traslado", "formTitle": "Compara con tus necesidades", "formHint": "Cambia pasajeros, maletas, presupuesto y tiempo disponible; las opciones de la demo se reordenan localmente, nada sale de esta máquina.", "loadDemo": "Recargar opciones de la demo", "loading": "Cargando opciones de la demo…", "run": "Comparar traslados", "result": "Resultado", "error": "No se pudo comparar. Revisa los valores e inténtalo de nuevo.", "limits": "Límites honestos: este planificador ordena opciones y precios que tú proporcionas con una puntuación ponderada simple. No tiene tráfico en vivo, horarios, precios dinámicos ni disponibilidad, y no reemplaza la orientación del aeropuerto, la aerolínea o el operador — confirma puntos de recogida y horarios antes de viajar. Las opciones de la demo son ficticias.", "footer": "ARA 1811 · funciona solo en 127.0.0.1 · sin cuenta, sin telemetría, sin red externa.", "feasible": "Opciones viables", "best": "Mejor en general", "cheapest": "Viable más barata", "fastest": "Viable más rápida", "minutes": "min", "cost": "costo", "score": "puntos", "reliability": "fiabilidad", "doorToDoor": "puerta a puerta", "capacity": "capacidad", "bags": "maletas", "passengers": "pasajeros", "notFeasible": "no viable", "warnings": "Alertas", "noWarnings": "Sin alertas: toda opción encaja en tus necesidades.", "recs": "Recomendaciones", "fPassengers": "Pasajeros", "fBags": "Maletas", "fBudget": "Presupuesto (total)", "fAvailable": "Minutos disponibles", "fBuffer": "Margen de seguridad (minutos)", "issue_too_small": "demasiado pequeño", "issue_too_slow": "demasiado lento", "issue_over_budget": "sobre el presupuesto", "warn_no_feasible": "Ninguna opción encaja — relaja presupuesto, tiempo o equipaje.", "warn_some_infeasible": "Algunas opciones no encajan en tus necesidades.", "warn_tight_time": "La mejor opción deja poco tiempo libre.", "rec_book_ahead": "Reserva el traslado elegido con anticipación cuando sea posible.", "rec_confirm_pickup": "Confirma el punto exacto de recogida en la acera de la terminal.", "rec_keep_buffer": "Mantén el margen de seguridad para filas y tráfico.", "rec_split_group": "Considera dividir el grupo o las maletas en dos vehículos.", "rec_raise_budget": "Subir el presupuesto o salir antes desbloquea más opciones."}}</script>
<script>
var I18N = JSON.parse(document.getElementById("i18n-data").textContent);
var lang = localStorage.getItem("ara1811-lang") || "en";
if (!I18N[lang]) lang = "en";
var demo = null;
function t(k){ return I18N[lang][k] || k; }
function esc(s){ return String(s).replace(/[&<>"']/g, function(c){ return {"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;","'":"&#39;"}[c]; }); }
function stat(v,k){ return '<div class="stat"><div class="v">'+v+'</div><div class="k">'+k+'</div></div>'; }
function fmtMin(m){ var h=Math.floor(m/60), r=m%60; return h>0 ? h+"h"+(r?(" "+r+"m"):"") : r+"m"; }
function render(){
  document.documentElement.lang = lang === "pt" ? "pt-BR" : lang;
  document.title = "ARA 1811 \u00b7 " + t("title");
  document.querySelectorAll("[data-i18n]").forEach(function(el){ el.textContent = t(el.getAttribute("data-i18n")); });
  document.querySelectorAll("[data-lang]").forEach(function(b){ b.classList.toggle("on", b.getAttribute("data-lang") === lang); });
  if (demo) renderDemo(demo);
}

function renderDemo(d){
  var s = d.summary;
  document.getElementById("stats").innerHTML =
    stat(s.feasibleCount + "/" + s.count, t("feasible")) + stat(esc(s.best || "-"), t("best")) +
    stat(esc(s.cheapestFeasible || "-"), t("cheapest")) + stat(esc(s.fastestFeasible || "-"), t("fastest"));
  var maxMin = Math.max.apply(null, d.options.map(function(o){ return o.minutes; }).concat([1]));
  document.getElementById("hero").innerHTML = '<div class="lanes">' + d.options.map(function(o, i){
    var pos = 8 + 84 * (o.minutes / maxMin);
    var issues = o.issues.map(function(x){ return t("issue_" + x); }).join(" \u00b7 ");
    return '<article class="lane' + (o.feasible ? "" : " infeasible") + '">' +
      '<div class="top"><span class="mode"><span class="rank">#' + (i + 1) + "</span>" + esc(o.mode) + "</span>" +
      '<span class="badge">' + o.score.toFixed(1) + " " + t("score") + "</span></div>" +
      '<div class="meta">' + o.minutes + " " + t("minutes") + " \u00b7 " + t("cost") + " " + o.cost.toFixed(2) +
      " \u00b7 " + t("reliability") + " " + o.reliability + "/5 \u00b7 " + t("capacity") + " " +
      o.maxPassengers + " " + t("passengers") + " / " + o.maxBags + " " + t("bags") +
      (o.doorToDoor ? " \u00b7 " + t("doorToDoor") : "") +
      (o.feasible ? "" : " \u00b7 <b>" + t("notFeasible") + ": " + issues + "</b>") + "</div>" +
      '<div class="track"><span class="vehicle" style="left:' + pos.toFixed(1) + '%">' + o.minutes + " " + t("minutes") + "</span></div>" +
      '<div class="meter"><i style="width:' + o.score.toFixed(1) + '%"></i></div></article>';
  }).join("") + "</div>";
  var warn = s.warnings.length
    ? s.warnings.map(function(w){ return "<li>" + t("warn_" + w) + "</li>"; }).join("")
    : "<li>" + t("noWarnings") + "</li>";
  document.getElementById("notes").innerHTML =
    "<h3>" + t("warnings") + '</h3><ul class="rec">' + warn + "</ul>" +
    "<h3>" + t("recs") + '</h3><ul class="rec">' +
    s.recommendations.map(function(r){ return "<li>" + t("rec_" + r) + "</li>"; }).join("") + "</ul>";
}
function buildPayload(){
  var num = function(id){ return parseFloat(document.getElementById(id).value); };
  var base = demo && demo.input ? demo.input : {};
  return { needs: { passengers: num("f-pax"), bags: num("f-bags"), budget: num("f-budget"),
             minutesAvailable: num("f-available"), bufferMinutes: num("f-buffer") },
           options: base.options };
}
function summarize(d){
  return t("best") + ": " + (d.summary.best || "-") + " \u00b7 " +
    d.summary.feasibleCount + "/" + d.summary.count + " " + t("feasible").toLowerCase();
}

function loadDemo(){
  fetch("/api/demo").then(function(r){ return r.json(); }).then(function(d){ demo = d; render(); })
    .catch(function(){ document.getElementById("hero").innerHTML = '<p class="muted">' + t("error") + '</p>'; });
}
document.querySelectorAll("[data-lang]").forEach(function(b){
  b.addEventListener("click", function(){ lang = b.getAttribute("data-lang"); localStorage.setItem("ara1811-lang", lang); render(); });
});
document.getElementById("reload").addEventListener("click", loadDemo);
document.getElementById("form").addEventListener("submit", function(ev){
  ev.preventDefault();
  var payload = buildPayload();
  fetch("/api/compare", { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify(payload) })
    .then(function(r){ return r.json().then(function(d){ if (!r.ok) throw new Error(d.error || "error"); return d; }); })
    .then(function(d){ demo = d; render(); document.getElementById("result").textContent = t("result") + ": " + summarize(d); })
    .catch(function(){ document.getElementById("result").textContent = t("error"); });
});
render(); loadDemo();
</script>
</body>
</html>
"#;
