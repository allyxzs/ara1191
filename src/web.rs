//! Trilingual page for ARA 1191 (EN default, PT, ES) — royal violet crown.
pub const PAGE: &str = r##"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1191 — Healthy Relationships Guide</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 520px at 8% -12%,#4c1d95,transparent),radial-gradient(820px 520px at 112% 112%,#701a75,transparent),#12051f;color:#f5f0ff}
.wrap{max-width:1180px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.08);border:1px solid rgba(255,255,255,.16);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#ede9fe;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#7c3aed,#c026d3);color:#fff}
h1{font-size:clamp(30px,5vw,54px);margin:18px 0 4px}.sub{color:#d8ccf5;max-width:760px;line-height:1.55}
.warn{margin-top:16px;border:1px solid #f5c451;background:rgba(245,196,81,.12);border-radius:18px;padding:14px 18px;line-height:1.55;color:#fdeec9}
.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,340px),1fr));gap:18px;margin-top:18px}
.card{background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.14);border-radius:28px;padding:22px;backdrop-filter:blur(14px)}
.crownbox{text-align:center}.big{font-size:clamp(56px,10vw,92px);font-weight:900;line-height:1;background:linear-gradient(90deg,#c4b5fd,#f0abfc,#f5c451);-webkit-background-clip:text;background-clip:text;color:transparent}
.band{display:inline-block;margin-top:10px;padding:8px 18px;border-radius:999px;background:rgba(168,85,247,.25);border:1px solid #a855f7;font-weight:800}
.meta{display:flex;flex-wrap:wrap;gap:10px;justify-content:center;margin-top:14px;color:#ddd6fe}
.meta span{background:rgba(255,255,255,.08);border-radius:999px;padding:7px 14px}
.slider{margin:16px 0}.slider label{display:flex;flex-wrap:wrap;justify-content:space-between;gap:8px;font-weight:700}
.slider output{color:#f5c451;font-size:20px}
input[type=range]{width:100%;accent-color:#a855f7;height:32px}
.btn{border:0;border-radius:999px;padding:14px 28px;font-weight:900;font-size:17px;background:linear-gradient(90deg,#7c3aed,#c026d3);color:#fff;cursor:pointer;margin-top:10px;width:100%}
.guide{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,280px),1fr));gap:14px;margin-top:14px}
.gcard{border-radius:22px;padding:18px;background:rgba(255,255,255,.06);border:1px solid rgba(245,196,81,.55)}
.gcard h3{margin:0 0 8px;color:#f5c451}.gcard li{line-height:1.5;margin:6px 0}
.note{color:#c9b8ef;font-size:14px;line-height:1.55}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">👑 ARA 1191</strong></div>
<nav class="pill"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<div class="warn" data-i18n="disclaimer"></div>
<div class="grid">
<section class="card crownbox">
<svg viewBox="0 0 360 190" width="100%" style="max-width:420px" role="img" aria-label="crown">
<path d="M30 160 L18 55 L105 105 L180 25 L255 105 L342 55 L330 160 Z" fill="rgba(124,58,237,.35)" stroke="#f5c451" stroke-width="5" stroke-linejoin="round"/>
<rect x="30" y="160" width="300" height="18" rx="9" fill="#f5c451"/>
<circle id="gem-communication" cx="55" cy="128" r="14" fill="#7c3aed" stroke="#fff" stroke-width="2"/>
<circle id="gem-respect" cx="105" cy="118" r="14" fill="#7c3aed" stroke="#fff" stroke-width="2"/>
<circle id="gem-boundaries" cx="155" cy="128" r="14" fill="#7c3aed" stroke="#fff" stroke-width="2"/>
<circle id="gem-trust" cx="205" cy="128" r="14" fill="#7c3aed" stroke="#fff" stroke-width="2"/>
<circle id="gem-autonomy" cx="255" cy="118" r="14" fill="#7c3aed" stroke="#fff" stroke-width="2"/>
<circle id="gem-repair" cx="305" cy="128" r="14" fill="#7c3aed" stroke="#fff" stroke-width="2"/>
</svg>
<div class="big" id="index">–</div><div><span data-i18n="index"></span> · <span data-i18n="mean"></span> <b id="mean">–</b>/5</div>
<div class="band" id="band">–</div>
<div class="meta"><span><span data-i18n="strongest"></span>: <b id="strongest">–</b></span>
<span><span data-i18n="weakest"></span>: <b id="weakest">–</b></span></div>
</section>
<section class="card"><h2 data-i18n="pillarsTitle"></h2><p class="note" data-i18n="hint"></p>
<div id="sliders"></div>
<button class="btn" id="run" data-i18n="evaluate"></button><p id="msg" class="note"></p></section>
</div>
<section class="card" style="margin-top:18px"><h2 data-i18n="guidance"></h2><div class="guide" id="guide"></div></section>
</div>
<script>
const PILLARS=["communication","respect","boundaries","trust","autonomy","repair"];
const I18N={
en:{title:"Healthy Relationships Guide",subtitle:"Six gems on one crown: score communication, respect, boundaries, trust, autonomy and repair from 0 to 5 and get a 0–100 index with practical next steps — private and offline.",disclaimer:"⚠️ Educational guide only: it does not replace therapy or a qualified professional. If there is violence, abuse or risk, seek professional help and local emergency services right away.",pillarsTitle:"Score the six pillars",hint:"Move each slider honestly (0 = absent, 5 = solid), then evaluate. Scores below 3 receive practical guidance.",evaluate:"Evaluate",index:"index /100",mean:"mean",strongest:"Strongest pillar",weakest:"Weakest pillar",guidance:"Practical guidance for weaker pillars",ok:"Assessment updated.",err:"Something went wrong. Check the scores.",communication:"Communication",respect:"Respect",boundaries:"Boundaries",trust:"Trust",autonomy:"Autonomy",repair:"Repair",maintenance:"Maintenance",strong:"Strong foundation",growing:"Growing",attention:"Needs attention",fragile:"Fragile — seek support",comm_listen:"Listen to understand: repeat back what you heard before replying.",comm_i_statements:"Use I-statements (I feel… when…) instead of accusations.",comm_checkin:"Schedule a short weekly check-in without screens.",resp_no_contempt:"Drop contempt, mockery and name-calling, even in conflict.",resp_appreciate:"Name one specific appreciation out loud every day.",resp_differences:"Treat differences as information, not as a threat.",bound_name:"Name your limits calmly and clearly, before resentment builds.",bound_say_no:"Practice saying no without over-explaining or apologizing excessively.",bound_respect_no:"Respect the other person's no the first time it is said.",trust_keep_word:"Keep small promises exactly; renegotiate early if you cannot.",trust_transparency:"Be transparent about plans, money and messages that affect both.",trust_consistency:"Be consistent: same values in public and in private.",auto_own_time:"Protect time alone and hobbies that are only yours.",auto_friendships:"Keep your own friendships and family ties alive.",auto_decisions:"Keep a voice in decisions; nobody decides everything alone.",repair_pause:"Pause when flooded; agree on a time to return to the topic.",repair_apologize:"Apologize specifically: what happened, impact, what changes.",repair_plan:"Agree on a concrete repair plan and review it together.",maint_celebrate:"Celebrate what is working; name it out loud.",maint_review:"Review the six pillars together every few months.",maint_gratitude:"Keep gratitude and small kindnesses in the routine."},
pt:{title:"Guia de Relações Saudáveis",subtitle:"Seis gemas numa coroa: dê notas de 0 a 5 para comunicação, respeito, limites, confiança, autonomia e reparação e receba um índice de 0–100 com próximos passos práticos — privado e offline.",disclaimer:"⚠️ Guia apenas educacional: não substitui terapia nem um profissional qualificado. Se houver violência, abuso ou risco, procure ajuda profissional e os serviços locais de emergência imediatamente.",pillarsTitle:"Avalie os seis pilares",hint:"Mova cada controle com honestidade (0 = ausente, 5 = sólido) e avalie. Notas abaixo de 3 recebem orientação prática.",evaluate:"Avaliar",index:"índice /100",mean:"média",strongest:"Pilar mais forte",weakest:"Pilar mais fraco",guidance:"Orientação prática para os pilares fracos",ok:"Avaliação atualizada.",err:"Algo deu errado. Confira as notas.",communication:"Comunicação",respect:"Respeito",boundaries:"Limites",trust:"Confiança",autonomy:"Autonomia",repair:"Reparação",maintenance:"Manutenção",strong:"Base forte",growing:"Em crescimento",attention:"Precisa de atenção",fragile:"Frágil — procure apoio",comm_listen:"Ouça para entender: repita o que ouviu antes de responder.",comm_i_statements:"Use frases em primeira pessoa (eu sinto… quando…) em vez de acusações.",comm_checkin:"Marque uma conversa curta semanal, sem telas.",resp_no_contempt:"Elimine desprezo, deboche e xingamentos, mesmo no conflito.",resp_appreciate:"Diga em voz alta um reconhecimento específico todos os dias.",resp_differences:"Trate diferenças como informação, não como ameaça.",bound_name:"Nomeie seus limites com calma e clareza, antes do ressentimento.",bound_say_no:"Pratique dizer não sem se explicar demais nem pedir desculpas em excesso.",bound_respect_no:"Respeite o não da outra pessoa já na primeira vez.",trust_keep_word:"Cumpra as pequenas promessas à risca; renegocie cedo se não puder.",trust_transparency:"Seja transparente sobre planos, dinheiro e mensagens que afetam os dois.",trust_consistency:"Seja consistente: mesmos valores em público e no privado.",auto_own_time:"Proteja um tempo só seu e hobbies que são só seus.",auto_friendships:"Mantenha vivas suas amizades e seus laços familiares.",auto_decisions:"Mantenha voz nas decisões; ninguém decide tudo sozinho.",repair_pause:"Pause quando estiver transbordando; combinem a hora de retomar.",repair_apologize:"Peça desculpas de forma específica: o que houve, impacto, o que muda.",repair_plan:"Combinem um plano concreto de reparação e revisem juntos.",maint_celebrate:"Celebre o que funciona; diga em voz alta.",maint_review:"Revisem os seis pilares juntos a cada poucos meses.",maint_gratitude:"Mantenha gratidão e pequenas gentilezas na rotina."},
es:{title:"Guía de Relaciones Saludables",subtitle:"Seis gemas en una corona: puntúa de 0 a 5 comunicación, respeto, límites, confianza, autonomía y reparación y recibe un índice de 0–100 con próximos pasos prácticos — privado y sin conexión.",disclaimer:"⚠️ Guía solo educativa: no sustituye la terapia ni a un profesional cualificado. Si hay violencia, abuso o riesgo, busca ayuda profesional y los servicios locales de emergencia de inmediato.",pillarsTitle:"Evalúa los seis pilares",hint:"Mueve cada control con honestidad (0 = ausente, 5 = sólido) y evalúa. Las notas menores que 3 reciben orientación práctica.",evaluate:"Evaluar",index:"índice /100",mean:"media",strongest:"Pilar más fuerte",weakest:"Pilar más débil",guidance:"Orientación práctica para los pilares débiles",ok:"Evaluación actualizada.",err:"Algo salió mal. Revisa las notas.",communication:"Comunicación",respect:"Respeto",boundaries:"Límites",trust:"Confianza",autonomy:"Autonomía",repair:"Reparación",maintenance:"Mantenimiento",strong:"Base fuerte",growing:"En crecimiento",attention:"Necesita atención",fragile:"Frágil — busca apoyo",comm_listen:"Escucha para entender: repite lo que oíste antes de responder.",comm_i_statements:"Usa frases en primera persona (yo siento… cuando…) en vez de acusaciones.",comm_checkin:"Agenda una conversación breve semanal, sin pantallas.",resp_no_contempt:"Elimina el desprecio, la burla y los insultos, incluso en conflicto.",resp_appreciate:"Di en voz alta un reconocimiento específico cada día.",resp_differences:"Trata las diferencias como información, no como amenaza.",bound_name:"Nombra tus límites con calma y claridad, antes del resentimiento.",bound_say_no:"Practica decir no sin sobreexplicar ni disculparte en exceso.",bound_respect_no:"Respeta el no de la otra persona desde la primera vez.",trust_keep_word:"Cumple las pequeñas promesas al pie de la letra; renegocia temprano si no puedes.",trust_transparency:"Sé transparente sobre planes, dinero y mensajes que afectan a ambos.",trust_consistency:"Sé consistente: los mismos valores en público y en privado.",auto_own_time:"Protege un tiempo solo tuyo y pasatiempos que sean solo tuyos.",auto_friendships:"Mantén vivas tus amistades y tus lazos familiares.",auto_decisions:"Mantén voz en las decisiones; nadie decide todo solo.",repair_pause:"Pausa cuando estés desbordado; acuerden la hora de retomar.",repair_apologize:"Pide perdón de forma específica: qué pasó, impacto, qué cambia.",repair_plan:"Acuerden un plan concreto de reparación y revísenlo juntos.",maint_celebrate:"Celebra lo que funciona; dilo en voz alta.",maint_review:"Revisen los seis pilares juntos cada pocos meses.",maint_gratitude:"Mantén la gratitud y las pequeñas amabilidades en la rutina."}};
let lang=localStorage.getItem("ara1191-lang")||"en"; if(!I18N[lang])lang="en";
let data=null; const vals={communication:4,respect:4.5,boundaries:2.5,trust:3.5,autonomy:4,repair:2};
function gemColor(v){return v>=4?"#c026d3":v>=3?"#7c3aed":"#f5c451";}
function buildSliders(){const t=I18N[lang];
 document.getElementById("sliders").innerHTML=PILLARS.map(p=>
 '<div class="slider"><label><span>'+t[p]+'</span><output id="out-'+p+'">'+vals[p].toFixed(1)+'</output></label>'+
 '<input type="range" min="0" max="5" step="0.5" value="'+vals[p]+'" data-p="'+p+'"></div>').join("");
 document.querySelectorAll("[data-p]").forEach(s=>s.oninput=()=>{vals[s.dataset.p]=+s.value;
  document.getElementById("out-"+s.dataset.p).textContent=(+s.value).toFixed(1);
  document.getElementById("gem-"+s.dataset.p).setAttribute("fill",gemColor(+s.value));});}
function render(){if(!data)return;const t=I18N[lang];
 document.getElementById("index").textContent=data.index.toFixed(1);
 document.getElementById("mean").textContent=data.mean.toFixed(2);
 document.getElementById("band").textContent=t[data.band];
 document.getElementById("strongest").textContent=t[data.strongest];
 document.getElementById("weakest").textContent=t[data.weakest];
 PILLARS.forEach(p=>document.getElementById("gem-"+p).setAttribute("fill",gemColor(data.pillars[p])));
 document.getElementById("guide").innerHTML=data.guidance.map(g=>
  '<div class="gcard"><h3>'+t[g.pillar]+'</h3><ul>'+g.steps.map(s=>"<li>"+t[s]+"</li>").join("")+"</ul></div>").join("");}
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 buildSliders(); render();}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1191-lang",lang);apply();});
document.getElementById("run").onclick=async()=>{try{
 const r=await fetch("/api/assess",{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify(vals)});
 if(!r.ok)throw 0; data=await r.json(); render();
 document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;apply();});
apply();
</script></body></html>
"##;
