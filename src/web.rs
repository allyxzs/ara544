//! Interface web do ARA 544: a porta da geladeira com ímãs e recados.
//!
//! O objeto é a geladeira — porta verde-menta com alça, ímãs coloridos de
//! letras, bilhetes de papel tortinhos presos por ímãs. HTML/CSS/JS inline,
//! sem CDN nem fonte externa.

pub const PORTA: u16 = 5440;

pub const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 544 · Família — quadro da geladeira</title>
<style>
*{box-sizing:border-box}body{margin:0;background:#8a6f55;
 background-image:repeating-linear-gradient(90deg,#93765c 0 90px,#846a50 90px 92px);
 font-family:'Segoe Print','Bradley Hand','Comic Sans MS',cursive;color:#33514a;padding:26px 14px}
.geladeira{max-width:920px;margin:0 auto;background:linear-gradient(160deg,#cfe5dc,#a9cabe 55%,#97bca9);
 border-radius:26px;padding:30px 38px 34px;position:relative;
 box-shadow:inset 0 0 0 3px rgba(255,255,255,.35),inset -18px 0 34px rgba(51,81,74,.18),0 22px 44px rgba(0,0,0,.4)}
.alca{position:absolute;right:22px;top:120px;width:14px;height:230px;border-radius:8px;
 background:linear-gradient(90deg,#7d9c8e,#d7e8df,#7d9c8e);box-shadow:2px 3px 6px rgba(0,0,0,.25)}
h1{margin:0;font-size:30px;font-weight:normal}
.sub{margin:2px 0 16px;color:#4c6f63;font-size:15px}
.imas{display:flex;gap:7px;flex-wrap:wrap;margin-bottom:18px}
.ima{width:38px;height:38px;border-radius:50%;display:flex;align-items:center;justify-content:center;
 color:#fff;font-weight:bold;font-size:18px;box-shadow:0 3px 5px rgba(0,0,0,.3),inset -3px -4px 6px rgba(0,0,0,.22)}
.bilhetes{display:grid;grid-template-columns:repeat(auto-fit,minmax(250px,1fr));gap:20px}
.bilhete{background:#fffdf2;padding:18px 18px 14px;position:relative;
 box-shadow:0 6px 14px rgba(51,81,74,.28);font-size:15px}
.bilhete:nth-child(odd){transform:rotate(-1.3deg)}.bilhete:nth-child(even){transform:rotate(1.1deg)}
.bilhete::before{content:"";position:absolute;top:-13px;left:50%;margin-left:-13px;width:26px;height:26px;
 border-radius:50%;background:radial-gradient(circle at 35% 32%,#f2c14e,#c98f1b);
 box-shadow:0 3px 5px rgba(0,0,0,.3)}
.bilhete h2{margin:4px 0 10px;font-size:18px;font-weight:normal;text-decoration:underline wavy #e9b44c}
.bilhete ul{list-style:none;margin:0;padding:0}.bilhete li{padding:2.5px 0}
.feita{text-decoration:line-through;color:#8aa79b}
.pts{float:right;color:#b5791f;font-size:13.5px}
.dia{color:#b5791f;display:inline-block;width:74px}
.lembrete{background:#ffe9a8}
form{display:flex;flex-wrap:wrap;gap:8px;align-items:end;margin-top:22px;background:rgba(255,255,255,.35);
 padding:14px 16px;border-radius:14px}
label{font-size:12.5px;color:#4c6f63;display:block}
input,select{font:inherit;font-size:15px;padding:6px 8px;border:1px solid #7d9c8e;border-radius:8px;background:#fffdf2}
button{font:inherit;background:#d95f4b;color:#fff;border:0;border-radius:999px;padding:9px 20px;cursor:pointer;
 box-shadow:0 3px 6px rgba(0,0,0,.25)}button:hover{background:#c44e3a}
.rodape{text-align:center;color:#4c6f63;font-size:13.5px;margin:20px 0 0}
</style></head><body>
<main class="geladeira">
 <div class="alca" aria-hidden="true"></div>
 <h1>Quadro da geladeira</h1>
 <p class="sub">ARA 544 · Família — agenda, tarefas e memórias, só nesta casa (e nesta máquina)</p>
 <div class="imas" id="imas" aria-hidden="true"></div>
 <div class="bilhetes">
  <section class="bilhete"><h2>Tarefas da casa</h2><ul id="tarefas"></ul>
   <p id="placar"></p></section>
  <section class="bilhete"><h2>Semana da família</h2><ul id="agenda"></ul></section>
  <section class="bilhete lembrete"><h2>Não esquecer!</h2><ul id="alertas"></ul></section>
  <section class="bilhete"><h2>Memórias no ímã</h2><ul id="memorias"></ul></section>
 </div>
 <form id="nova">
  <span><label for="titulo">Nova tarefa</label><input id="titulo" required size="24" placeholder="Ex.: molhar a samambaia"></span>
  <span><label for="quem">Quem</label><select id="quem"></select></span>
  <span><label for="pontos">Pontos</label><input id="pontos" type="number" min="1" max="9" value="2" style="width:62px"></span>
  <button type="submit">Prender no quadro</button>
 </form>
 <p class="rodape">Nenhum recado sai da geladeira: tudo roda local, sem conta e sem nuvem.</p>
</main>
<script>
const cores=["#d95f4b","#e9b44c","#5b8e7d","#4a6fa5","#9b5de5","#ef7aa0"];
const dias={seg:"segunda",ter:"terça",qua:"quarta",qui:"quinta",sex:"sexta",sab:"sábado",dom:"domingo"};
let dados=null;
function desenhar(d){
 dados=d;
 document.getElementById("imas").innerHTML=d.membros.map((m,i)=>
  '<span class="ima" style="background:'+cores[i%6]+'">'+m.nome[0]+"</span>").join("")
  +'<span class="ima" style="background:#33514a">5</span><span class="ima" style="background:#33514a">4</span><span class="ima" style="background:#33514a">4</span>';
 document.getElementById("quem").innerHTML=d.membros.map(m=>"<option>"+m.nome+"</option>").join("");
 document.getElementById("tarefas").innerHTML=d.tarefas.map(t=>
  '<li class="'+(t.feita?"feita":"")+'">'+(t.feita?"✓ ":"○ ")+t.titulo+" — "+t.responsavel+
  '<span class="pts">'+t.pontos+" pts</span></li>").join("");
 document.getElementById("placar").textContent="Placar: "+
  Object.entries(d.resumo.pontos_por_membro).map(([n,p])=>n+" "+p).join(" · ")+
  " ("+d.resumo.tarefas_feitas+"/"+d.resumo.tarefas_total+" feitas)";
 document.getElementById("agenda").innerHTML=d.compromissos.map(c=>
  '<li><span class="dia">'+dias[c.dia]+" "+c.hora+"</span>"+c.titulo+" ("+c.quem+")</li>").join("");
 document.getElementById("alertas").innerHTML=d.resumo.alertas.map(a=>"<li>📌 "+a+"</li>").join("")
  +d.resumo.proximos_aniversarios.map(a=>"<li>🎂 "+a.nome+": faltam "+a.dias+" dias</li>").join("");
 document.getElementById("memorias").innerHTML=d.memorias.slice()
  .sort((a,b)=>b.data.localeCompare(a.data))
  .map(m=>"<li>📷 "+m.data.split("-").reverse().join("/")+" — "+m.titulo+"</li>").join("");
}
fetch("/api/demo").then(r=>r.json()).then(desenhar);
// Reconstrói o arquivo-texto da família e pede o resumo ao servidor local.
function paraTexto(extra){
 const l=[];
 dados.membros.forEach(m=>l.push("membro|"+m.nome+"|"+m.aniversario));
 dados.tarefas.forEach(t=>l.push("tarefa|"+t.titulo+"|"+t.responsavel+"|"+t.pontos+"|"+(t.feita?"feita":"aberta")));
 if(extra)l.push(extra);
 dados.compromissos.forEach(c=>l.push("compromisso|"+c.dia+"|"+c.hora+"|"+c.titulo+"|"+c.quem));
 dados.memorias.forEach(m=>l.push("memoria|"+m.data+"|"+m.titulo));
 return l.join("\n");
}
document.getElementById("nova").addEventListener("submit",e=>{
 e.preventDefault();
 const linha="tarefa|"+document.getElementById("titulo").value+"|"+
  document.getElementById("quem").value+"|"+document.getElementById("pontos").value+"|aberta";
 fetch("/api/analisar",{method:"POST",headers:{"Content-Type":"text/plain"},body:paraTexto(linha)})
  .then(r=>r.json()).then(desenhar);
 e.target.reset();
});
</script></body></html>
"##;
