//! Página do dashboard embutida no binário (HTML + CSS + JS em um texto só).
//! Estilo Marcio: tema escuro azul/cinza com opção clara, Liquid Glass,
//! abas Hoje/Estudos/Vagas/Finanças/Dívidas/Tarefas/Novidades, pt-BR.

pub const PAGINA: &str = r###"<!DOCTYPE html>
<html lang="pt-BR" data-tema="escuro">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Dashboard do Marcio — Rust</title>
<style>
  :root{
    --fundo-1:#0b1220; --fundo-2:#111827;
    --vidro:rgba(255,255,255,.06); --borda:rgba(255,255,255,.14);
    --texto:#e5edf7; --texto-2:#94a3b8;
    --ciano:#38bdf8; --azul:#2563eb;
    --ok:#34d399; --alerta:#fbbf24; --erro:#f87171;
  }
  [data-tema="claro"]{
    --fundo-1:#eef2f7; --fundo-2:#dbe7f3;
    --vidro:rgba(255,255,255,.65); --borda:rgba(15,23,42,.10);
    --texto:#0f172a; --texto-2:#64748b;
  }
  *{box-sizing:border-box}
  body{
    margin:0; min-height:100vh; color:var(--texto);
    font-family:Inter,system-ui,-apple-system,"Segoe UI",sans-serif;
    background:
      radial-gradient(900px 480px at 85% -10%, rgba(56,189,248,.22), transparent 60%),
      radial-gradient(700px 420px at -10% 30%, rgba(37,99,235,.18), transparent 60%),
      linear-gradient(160deg,var(--fundo-1),var(--fundo-2));
    background-attachment:fixed;
    padding:20px 16px 96px;
  }
  .topo{max-width:880px;margin:0 auto 16px;display:flex;align-items:center;gap:12px;flex-wrap:wrap}
  .topo h1{font-size:24px;margin:0;font-weight:700;letter-spacing:-.01em;
    background:linear-gradient(90deg,var(--texto),var(--ciano));
    -webkit-background-clip:text;background-clip:text;color:transparent}
  .topo .sub{color:var(--texto-2);font-size:13px;width:100%}
  .espaco{flex:1}
  .vidro{
    background:var(--vidro); border:1px solid var(--borda); border-radius:18px;
    backdrop-filter:blur(16px); -webkit-backdrop-filter:blur(16px);
    box-shadow:0 10px 30px rgba(0,0,0,.18), inset 0 1px 0 rgba(255,255,255,.12);
  }
  .botao{
    border:1px solid var(--borda); background:var(--vidro); color:var(--texto);
    border-radius:12px; padding:8px 14px; cursor:pointer; font-size:14px;
    backdrop-filter:blur(16px); transition:opacity .15s ease;
  }
  .botao:hover{opacity:.88}
  .primario{background:linear-gradient(120deg,var(--azul),var(--ciano));color:#fff;border:none;font-weight:600}
  .perigo{color:var(--erro)}
  main{max-width:880px;margin:0 auto;display:grid;gap:14px}
  .grade{display:grid;grid-template-columns:repeat(auto-fit,minmax(170px,1fr));gap:14px}
  .cartao{padding:16px;transition:transform .15s ease,border-color .15s ease}
  .cartao:hover{transform:translateY(-2px);border-color:rgba(56,189,248,.45)}
  .links{display:grid;grid-template-columns:repeat(auto-fit,minmax(130px,1fr));gap:10px}
  .links a{
    display:flex;align-items:center;gap:8px;padding:12px 14px;border-radius:14px;
    border:1px solid var(--borda);background:var(--vidro);color:var(--texto);
    text-decoration:none;font-size:14px;font-weight:550;transition:transform .15s ease,border-color .15s ease;
  }
  .links a:hover{transform:translateY(-2px);border-color:rgba(56,189,248,.55)}
  .links .ponto{width:9px;height:9px;border-radius:50%;background:linear-gradient(120deg,var(--azul),var(--ciano));flex:none}
  .player{position:relative;width:100%;aspect-ratio:16/9;border-radius:14px;overflow:hidden;background:#000}
  .player iframe{position:absolute;inset:0;width:100%;height:100%;border:0}
  .toques{display:grid;grid-template-columns:repeat(auto-fit,minmax(180px,1fr));gap:14px}
  .toque{padding:16px}
  .toque .rotulo{font-size:12px;text-transform:uppercase;letter-spacing:.06em;color:var(--ciano);font-weight:700}
  .toque p{margin:8px 0 0;color:var(--texto-2);font-size:14px;line-height:1.5}
  .cartao h2{font-size:13px;text-transform:uppercase;letter-spacing:.06em;color:var(--texto-2);margin:0 0 8px}
  .numero{font-size:30px;font-weight:700}
  .detalhe{color:var(--texto-2);font-size:13px;margin-top:4px}
  .lista{display:grid;gap:10px}
  .item{display:flex;align-items:center;gap:10px;padding:12px 14px}
  .item .principal{flex:1;min-width:0}
  .item .titulo{font-weight:600;overflow-wrap:anywhere}
  .item .meta{color:var(--texto-2);font-size:13px}
  .feita .titulo{text-decoration:line-through;color:var(--texto-2)}
  form.adicionar{display:grid;gap:10px;padding:16px}
  form.adicionar h2{margin:0;font-size:15px}
  .campos{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:10px}
  input,select{
    width:100%;padding:10px 12px;border-radius:12px;border:1px solid var(--borda);
    background:var(--vidro);color:var(--texto);font-size:14px;
  }
  [data-tema="escuro"] select option{color:#0f172a}
  .abas{
    position:fixed;left:50%;transform:translateX(-50%);bottom:16px;z-index:10;
    display:flex;gap:4px;padding:6px;border-radius:999px;max-width:calc(100vw - 24px);overflow-x:auto;
  }
  .abas button{
    border:none;background:transparent;color:var(--texto-2);cursor:pointer;
    padding:9px 16px;border-radius:999px;font-size:14px;white-space:nowrap;
  }
  .abas button.ativa{background:linear-gradient(120deg,var(--azul),var(--ciano));color:#fff;font-weight:600}
  .oculto{display:none!important}
  .aviso{padding:12px 16px;color:var(--texto-2);font-size:14px}
  #login{
    position:fixed;inset:0;display:grid;place-items:center;padding:20px;z-index:20;
    background:linear-gradient(160deg,var(--fundo-1),var(--fundo-2));
  }
  #login form{width:min(360px,100%);padding:24px;display:grid;gap:12px}
  #login h2{margin:0}
  #login p{margin:0;color:var(--texto-2);font-size:14px}
  .erro-texto{color:var(--erro);font-size:14px;min-height:18px}
  ul.novidades{margin:0;padding-left:20px;display:grid;gap:6px;color:var(--texto-2)}
  ul.novidades b{color:var(--texto)}
  .barra{height:10px;border-radius:999px;background:var(--borda);overflow:hidden;margin-top:10px}
  .barra div{height:100%;border-radius:999px;background:linear-gradient(90deg,var(--azul),var(--ciano))}
  .barra div.alerta{background:linear-gradient(90deg,var(--alerta),var(--erro))}
  ol.ordem{margin:8px 0 0;padding-left:22px;display:grid;gap:6px}
  ol.ordem .porque{color:var(--texto-2);font-size:13px}
  .duas{display:grid;grid-template-columns:repeat(auto-fit,minmax(240px,1fr));gap:14px}
</style>
</head>
<body>

<div id="login" class="oculto">
  <form class="vidro" id="form-login">
    <h2>Dashboard do Marcio</h2>
    <p>Digite sua senha para entrar.</p>
    <input type="password" id="senha" placeholder="Senha" autocomplete="current-password" required>
    <div class="erro-texto" id="login-erro"></div>
    <button class="botao primario" type="submit">Entrar</button>
  </form>
</div>

<header class="topo">
  <h1>Dashboard do Marcio</h1>
  <span class="detalhe" id="modo"></span>
  <div class="espaco"></div>
  <button class="botao" id="tema" type="button">Tema claro</button>
  <button class="botao oculto" id="sair" type="button">Sair</button>
  <div class="sub">Versão em Rust (Axum + sqlx) · v0.2.0</div>
</header>

<main>
  <section data-aba="hoje">
    <div class="grade">
      <div class="vidro cartao"><h2>Tarefas abertas</h2><div class="numero" id="ind-tarefas">–</div><div class="detalhe">para hoje e próximos dias</div></div>
      <div class="vidro cartao"><h2>Estudo registrado</h2><div class="numero" id="ind-estudos">–</div><div class="detalhe">minutos no total</div></div>
      <div class="vidro cartao"><h2>Vagas em andamento</h2><div class="numero" id="ind-vagas">–</div><div class="detalhe">candidaturas acompanhadas</div></div>
      <div class="vidro cartao"><h2>Saldo lançado</h2><div class="numero" id="ind-financas">–</div><div class="detalhe">receitas menos despesas</div></div>
    </div>
    <div style="height:14px"></div>
    <div class="vidro aviso" id="aviso-modo"></div>
    <div style="height:14px"></div>
    <div class="vidro cartao">
      <h2>Musiquinha</h2>
      <div class="player oculto" id="player-caixa"></div>
      <div class="detalhe" id="player-vazio">Cole o link de um vídeo ou playlist do YouTube e ele fica salvo aqui. Sem autoplay: você aperta o play.</div>
      <form id="form-youtube" style="display:grid;gap:10px;margin-top:12px">
        <div class="campos">
          <input name="youtube_url" id="youtube-url" placeholder="Link ou ID do vídeo/playlist do YouTube">
        </div>
        <button class="botao primario" type="submit">Salvar no player</button>
      </form>
    </div>
    <div style="height:14px"></div>
    <div class="vidro cartao">
      <h2>Links rápidos</h2>
      <div class="links" style="margin-top:10px">
        <a href="https://www.netflix.com" target="_blank" rel="noopener"><span class="ponto"></span>Netflix</a>
        <a href="https://www.youtube.com" target="_blank" rel="noopener"><span class="ponto"></span>YouTube</a>
        <a href="https://open.spotify.com" target="_blank" rel="noopener"><span class="ponto"></span>Spotify</a>
        <a href="https://discord.com/app" target="_blank" rel="noopener"><span class="ponto"></span>Discord</a>
        <a href="https://github.com/bowiesleeper" target="_blank" rel="noopener"><span class="ponto"></span>GitHub</a>
        <a href="https://www.linkedin.com/in/marcio-gustavo-da-silva-b5835825a/" target="_blank" rel="noopener"><span class="ponto"></span>LinkedIn</a>
        <a href="https://www.netacad.com/pt/courses/networking-basics" target="_blank" rel="noopener"><span class="ponto"></span>Cisco NetAcad</a>
        <a href="https://mail.google.com" target="_blank" rel="noopener"><span class="ponto"></span>Gmail</a>
      </div>
    </div>
    <div style="height:14px"></div>
    <div class="toques">
      <div class="vidro toque"><div class="rotulo">Detective Conan</div>
        <p>Um caso de cada vez, uma pista de cada vez. A verdade aparece para quem observa com calma.</p></div>
      <div class="vidro toque"><div class="rotulo">Aurora</div>
        <p>A gata laranja oficial da casa futura. Por enquanto, ela fiscaliza os estudos da janela.</p></div>
      <div class="vidro toque"><div class="rotulo">Filosofia</div>
        <p>Han, Camus, Dostoiévski e Pessoa na estante: pensar devagar num mundo que cobra pressa.</p></div>
      <div class="vidro toque"><div class="rotulo">Redes · CCST</div>
        <p>Networking Basics em andamento. Foco da vez: IPv4 e sub-redes, 45 minutos por sessão.</p></div>
    </div>
  </section>

  <section data-aba="estudos" class="oculto">
    <form class="vidro adicionar" id="form-estudo">
      <h2>Registrar estudo</h2>
      <div class="campos">
        <input name="tema" placeholder="Tema (ex.: IPv4 e sub-redes)" required>
        <input name="minutos" type="number" min="1" placeholder="Minutos" required>
        <input name="data" type="date">
      </div>
      <button class="botao primario" type="submit">Adicionar</button>
    </form>
    <div style="height:14px"></div>
    <div class="lista" id="lista-estudos"></div>
  </section>

  <section data-aba="vagas" class="oculto">
    <form class="vidro adicionar" id="form-vaga">
      <h2>Adicionar vaga</h2>
      <div class="campos">
        <input name="empresa" placeholder="Empresa" required>
        <input name="cargo" placeholder="Cargo" required>
        <select name="status">
          <option>A enviar</option><option>Enviada</option>
          <option>Em processo</option><option>Encerrada</option>
        </select>
        <input name="prazo" type="date">
      </div>
      <button class="botao primario" type="submit">Adicionar</button>
    </form>
    <div style="height:14px"></div>
    <div class="lista" id="lista-vagas"></div>
  </section>

  <section data-aba="financas" class="oculto">
    <form class="vidro adicionar" id="form-financa">
      <h2>Lançar valor</h2>
      <div class="campos">
        <input name="descricao" placeholder="Descrição" required>
        <select name="tipo"><option value="despesa">Despesa</option><option value="receita">Receita</option></select>
        <input name="valor" type="number" min="0" step="0.01" placeholder="Valor em R$" required>
        <input name="vencimento" type="date">
      </div>
      <button class="botao primario" type="submit">Adicionar</button>
    </form>
    <div style="height:14px"></div>
    <div class="lista" id="lista-financas"></div>
  </section>

  <section data-aba="dividas" class="oculto">
    <div class="grade">
      <div class="vidro cartao"><h2>Parcelas por mês</h2><div class="numero" id="div-parcelas">–</div><div class="detalhe" id="div-parcelas-sub"></div></div>
      <div class="vidro cartao"><h2>Renda comprometida</h2><div class="numero" id="div-percentual">–</div><div class="barra"><div id="div-barra" style="width:0%"></div></div><div class="detalhe" id="div-percentual-sub"></div></div>
      <div class="vidro cartao"><h2>Saldo devedor estimado</h2><div class="numero" id="div-saldo">–</div><div class="detalhe">valor presente das parcelas restantes</div></div>
      <div class="vidro cartao"><h2>Sobra do mês</h2><div class="numero" id="div-sobra">–</div><div class="detalhe">renda menos parcelas</div></div>
    </div>
    <div style="height:14px"></div>
    <form class="vidro adicionar" id="form-renda">
      <h2>Sua renda mensal</h2>
      <div class="campos">
        <input name="renda_mensal" id="renda-mensal" type="number" min="0" step="0.01" placeholder="Renda mensal em R$">
      </div>
      <button class="botao primario" type="submit">Salvar renda</button>
    </form>
    <div style="height:14px"></div>
    <form class="vidro adicionar" id="form-divida">
      <h2>Lançar dívida ou consignado</h2>
      <div class="campos">
        <input name="nome" placeholder="Nome (ex.: consignado banco X)" required>
        <select name="tipo">
          <option value="consignado">Consignado</option>
          <option value="cartão">Cartão</option>
          <option value="empréstimo">Empréstimo</option>
          <option value="financiamento">Financiamento</option>
          <option value="outra">Outra</option>
        </select>
        <input name="parcela" type="number" min="0.01" step="0.01" placeholder="Parcela em R$" required>
        <input name="parcelas_restantes" type="number" min="1" max="600" placeholder="Parcelas restantes" required>
        <input name="juros_mensal" type="number" min="0" max="100" step="0.01" placeholder="Juros % ao mês (opcional)">
        <input name="vencimento" type="date">
      </div>
      <button class="botao primario" type="submit">Adicionar dívida</button>
    </form>
    <div style="height:14px"></div>
    <div class="lista" id="lista-dividas"></div>
    <div style="height:14px"></div>
    <div class="vidro cartao">
      <h2>Linha do tempo — quando termina e quanto libera</h2>
      <div class="lista" id="div-linha-tempo" style="margin-top:10px"></div>
    </div>
    <div style="height:14px"></div>
    <div class="duas">
      <div class="vidro cartao">
        <h2>Ordem de ataque — maior taxa primeiro</h2>
        <div class="detalhe">Avalanche: ataca os juros mais caros e economiza mais no total.</div>
        <ol class="ordem" id="div-avalanche"></ol>
      </div>
      <div class="vidro cartao">
        <h2>Ordem de ataque — menor saldo primeiro</h2>
        <div class="detalhe">Bola de neve: quita a menor antes e libera parcela mais cedo.</div>
        <ol class="ordem" id="div-neve"></ol>
      </div>
    </div>
    <div style="height:14px"></div>
    <div class="vidro aviso" id="div-estrategia-nota"></div>
    <div style="height:14px"></div>
    <div class="vidro cartao">
      <h2>Simulação de quitação</h2>
      <div class="campos" style="margin-top:10px">
        <input id="div-extra" type="number" min="0" step="10" placeholder="Extra por mês em R$">
        <select id="div-estrategia">
          <option value="avalanche">Maior taxa primeiro</option>
          <option value="neve">Menor saldo primeiro</option>
        </select>
      </div>
      <div class="grade" id="div-simulacao" style="margin-top:14px"></div>
      <div class="detalhe" id="div-simulacao-nota" style="margin-top:10px"></div>
    </div>
  </section>

  <section data-aba="tarefas" class="oculto">
    <form class="vidro adicionar" id="form-tarefa">
      <h2>Nova tarefa</h2>
      <div class="campos">
        <input name="titulo" placeholder="O que precisa ser feito?" required>
        <input name="prazo" type="date">
      </div>
      <button class="botao primario" type="submit">Adicionar</button>
    </form>
    <div style="height:14px"></div>
    <div class="lista" id="lista-tarefas"></div>
  </section>

  <section data-aba="novidades" class="oculto">
    <div class="vidro cartao">
      <h2>Novidades</h2>
      <ul class="novidades">
        <li><b>v0.2.0</b> — aba <b>Dívidas</b>: Organizador de Dívidas e Consignados dentro do dashboard, salvo no banco.</li>
        <li>Renda mensal editável, parcelas/mês, % da renda comprometido, saldo devedor estimado e sobra.</li>
        <li>Linha do tempo de término com quanto libera por mês, ordens de ataque maior taxa × menor saldo e simulação com extra mensal.</li>
        <li>Login com trava: 5 senhas erradas bloqueiam por 5 minutos, com atraso progressivo entre tentativas.</li>
        <li>Player do YouTube embutido na aba Hoje: cole link ou ID de vídeo/playlist, fica salvo, sem autoplay.</li>
        <li>Links rápidos (Netflix, YouTube, Spotify, Discord, GitHub, LinkedIn, Cisco NetAcad, Gmail) e toques pessoais: Conan, Aurora, filosofia e CCST.</li>
        <li>Visual mais bonito: brilho azul no fundo, título em degradê e cartões com leve elevação ao passar o mouse.</li>
        <li><b>v0.1.0</b> — esqueleto em Rust: Axum + sqlx + Postgres.</li>
        <li>Abas Hoje, Estudos, Vagas, Finanças, Tarefas e Novidades no Estilo Marcio, com tema claro.</li>
        <li>Sem banco configurado, roda em modo memória com exemplos genéricos.</li>
        <li>Com <b>DATABASE_URL</b>, salva de verdade no Postgres (Supabase).</li>
        <li>Login de usuário único por senha (<b>DASHBOARD_PASSWORD</b>) com cookie de sessão.</li>
      </ul>
    </div>
  </section>
</main>

<nav class="abas vidro" id="abas">
  <button data-ir="hoje" class="ativa" type="button">Hoje</button>
  <button data-ir="estudos" type="button">Estudos</button>
  <button data-ir="vagas" type="button">Vagas</button>
  <button data-ir="financas" type="button">Finanças</button>
  <button data-ir="dividas" type="button">Dívidas</button>
  <button data-ir="tarefas" type="button">Tarefas</button>
  <button data-ir="novidades" type="button">Novidades</button>
</nav>

<script>
const $ = (s) => document.querySelector(s);
const reais = (v) => v.toLocaleString("pt-BR", { style: "currency", currency: "BRL" });
const esc = (t) => String(t ?? "").replace(/[&<>"']/g, (c) => ({"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;","'":"&#39;"}[c]));

const temaSalvo = localStorage.getItem("tema-dashboard-rust");
if (temaSalvo) document.documentElement.dataset.tema = temaSalvo;
function rotuloTema(){ $("#tema").textContent = document.documentElement.dataset.tema === "claro" ? "Tema escuro" : "Tema claro"; }
rotuloTema();
$("#tema").onclick = () => {
  const novo = document.documentElement.dataset.tema === "claro" ? "escuro" : "claro";
  document.documentElement.dataset.tema = novo;
  localStorage.setItem("tema-dashboard-rust", novo);
  rotuloTema();
};

$("#abas").addEventListener("click", (e) => {
  const botao = e.target.closest("button[data-ir]");
  if (!botao) return;
  document.querySelectorAll("#abas button").forEach((b) => b.classList.toggle("ativa", b === botao));
  document.querySelectorAll("section[data-aba]").forEach((s) =>
    s.classList.toggle("oculto", s.dataset.aba !== botao.dataset.ir));
});

async function api(caminho, opcoes = {}) {
  const r = await fetch(caminho, { headers: { "Content-Type": "application/json" }, ...opcoes });
  if (r.status === 401 && caminho !== "/login") { mostrarLogin(); throw new Error("login necessário"); }
  if (!r.ok) throw new Error((await r.json().catch(() => ({}))).erro || "erro inesperado");
  return r.json();
}

function mostrarLogin(){ $("#login").classList.remove("oculto"); }
$("#form-login").addEventListener("submit", async (e) => {
  e.preventDefault();
  $("#login-erro").textContent = "";
  try {
    await api("/login", { method: "POST", body: JSON.stringify({ senha: $("#senha").value }) });
    $("#login").classList.add("oculto");
    $("#sair").classList.remove("oculto");
    carregar();
  } catch (e) { $("#login-erro").textContent = e.message || "Senha incorreta."; }
});
$("#sair").onclick = async () => { await fetch("/logout", { method: "POST" }); location.reload(); };

let dados = { tarefas: [], estudos: [], vagas: [], financas: [], dividas: [], renda_mensal: 0, youtube_url: "" };

function desenhar() {
  $("#ind-tarefas").textContent = dados.tarefas.filter((t) => !t.feita).length;
  $("#ind-estudos").textContent = dados.estudos.reduce((s, e) => s + e.minutos, 0);
  $("#ind-vagas").textContent = dados.vagas.filter((v) => v.status !== "Encerrada").length;
  const saldo = dados.financas.reduce((s, f) => s + (f.tipo === "receita" ? f.valor : -f.valor), 0);
  $("#ind-financas").textContent = reais(saldo);

  $("#lista-tarefas").innerHTML = dados.tarefas.map((t) => `
    <div class="vidro item ${t.feita ? "feita" : ""}">
      <input type="checkbox" data-feita="${t.id}" ${t.feita ? "checked" : ""} style="width:auto">
      <div class="principal"><div class="titulo">${esc(t.titulo)}</div>
      <div class="meta">${t.prazo ? "Prazo: " + esc(t.prazo) : "Sem prazo"}</div></div>
      <button class="botao perigo" data-apagar="tarefas:${t.id}" type="button">Excluir</button>
    </div>`).join("") || '<div class="vidro aviso">Nenhuma tarefa ainda.</div>';

  $("#lista-estudos").innerHTML = dados.estudos.map((e) => `
    <div class="vidro item"><div class="principal">
      <div class="titulo">${esc(e.tema)}</div>
      <div class="meta">${e.minutos} min${e.data ? " · " + esc(e.data) : ""}</div></div>
      <button class="botao perigo" data-apagar="estudos:${e.id}" type="button">Excluir</button>
    </div>`).join("") || '<div class="vidro aviso">Nenhum estudo registrado ainda.</div>';

  $("#lista-vagas").innerHTML = dados.vagas.map((v) => `
    <div class="vidro item"><div class="principal">
      <div class="titulo">${esc(v.empresa)} — ${esc(v.cargo)}</div>
      <div class="meta">${esc(v.status)}${v.prazo ? " · prazo " + esc(v.prazo) : ""}</div></div>
      <button class="botao perigo" data-apagar="vagas:${v.id}" type="button">Excluir</button>
    </div>`).join("") || '<div class="vidro aviso">Nenhuma vaga ainda.</div>';

  $("#lista-financas").innerHTML = dados.financas.map((f) => `
    <div class="vidro item"><div class="principal">
      <div class="titulo">${esc(f.descricao)}</div>
      <div class="meta">${f.tipo === "receita" ? "Receita" : "Despesa"}${f.vencimento ? " · vence " + esc(f.vencimento) : ""}</div></div>
      <b style="color:${f.tipo === "receita" ? "var(--ok)" : "var(--erro)"}">${f.tipo === "receita" ? "+" : "−"} ${reais(f.valor)}</b>
      <button class="botao perigo" data-apagar="financas:${f.id}" type="button">Excluir</button>
    </div>`).join("") || '<div class="vidro aviso">Nenhum lançamento ainda.</div>';
}

function saldoDe(d) {
  const i = (d.juros_mensal || 0) / 100;
  if (i > 0) return d.parcela * (1 - Math.pow(1 + i, -d.parcelas_restantes)) / i;
  return d.parcela * d.parcelas_restantes;
}
const pct = (v) => v.toLocaleString("pt-BR", { maximumFractionDigits: 1 }) + "%";
const mesAno = (data) => data.toLocaleDateString("pt-BR", { month: "short", year: "numeric" }).replace(".", "");
function dataTermino(d) {
  const agora = new Date();
  return new Date(agora.getFullYear(), agora.getMonth() + d.parcelas_restantes - 1, 1);
}
function porAvalanche(lista) {
  return lista.slice().sort((a, b) => ((b.juros_mensal || 0) - (a.juros_mensal || 0)) || (saldoDe(a) - saldoDe(b)));
}
function porNeve(lista) {
  return lista.slice().sort((a, b) => saldoDe(a) - saldoDe(b));
}
function simular(extra, estrategia) {
  const ds = dados.dividas.map((d) => ({ nome: d.nome, saldo: saldoDe(d), parcela: d.parcela, i: (d.juros_mensal || 0) / 100 }));
  const orcamento = ds.reduce((s, d) => s + d.parcela, 0) + extra;
  let meses = 0, juros = 0;
  const ordem = [];
  while (ds.some((d) => d.saldo > 0.005) && meses < 600) {
    meses++;
    ds.forEach((d) => { if (d.saldo > 0) { const j = d.saldo * d.i; d.saldo += j; juros += j; } });
    let disponivel = orcamento;
    ds.forEach((d) => {
      if (d.saldo > 0 && disponivel > 0) {
        const p = Math.min(d.parcela, d.saldo, disponivel);
        d.saldo -= p; disponivel -= p;
        if (d.saldo <= 0.005 && !ordem.includes(d.nome)) ordem.push(d.nome);
      }
    });
    let guarda = 0;
    while (disponivel > 0.005 && guarda++ < 100) {
      const vivos = ds.filter((d) => d.saldo > 0.005);
      if (!vivos.length) break;
      vivos.sort((a, b) => estrategia === "avalanche" ? ((b.i - a.i) || (a.saldo - b.saldo)) : (a.saldo - b.saldo));
      const alvo = vivos[0];
      const p = Math.min(alvo.saldo, disponivel);
      alvo.saldo -= p; disponivel -= p;
      if (alvo.saldo <= 0.005 && !ordem.includes(alvo.nome)) ordem.push(alvo.nome);
    }
  }
  return { meses, juros, quitou: !ds.some((d) => d.saldo > 0.005), ordem };
}
function duracao(meses) {
  if (meses < 12) return meses + (meses === 1 ? " mês" : " meses");
  const a = Math.floor(meses / 12), m = meses % 12;
  return a + (a === 1 ? " ano" : " anos") + (m ? " e " + m + (m === 1 ? " mês" : " meses") : "");
}
function desenharDividas() {
  const dividas = dados.dividas;
  const renda = dados.renda_mensal || 0;
  const totalParcela = dividas.reduce((s, d) => s + d.parcela, 0);
  const totalSaldo = dividas.reduce((s, d) => s + saldoDe(d), 0);
  const consignado = dividas.filter((d) => d.tipo === "consignado").reduce((s, d) => s + d.parcela, 0);

  $("#div-parcelas").textContent = reais(totalParcela);
  $("#div-parcelas-sub").textContent = dividas.length
    ? dividas.length + (dividas.length === 1 ? " dívida ativa" : " dívidas ativas") +
      (consignado > 0 ? " · " + reais(consignado) + " em consignados" : "")
    : "Nenhuma dívida lançada ainda.";
  if (renda > 0) {
    const p = totalParcela / renda * 100;
    $("#div-percentual").textContent = pct(p);
    $("#div-barra").style.width = Math.min(p, 100) + "%";
    $("#div-barra").className = p > 30 ? "alerta" : "";
    $("#div-percentual-sub").textContent = p <= 30
      ? "Dentro de um limite saudável (até 30% da renda)."
      : "Acima de 30% da renda: atenção redobrada com novas parcelas.";
  } else {
    $("#div-percentual").textContent = "–";
    $("#div-barra").style.width = "0%";
    $("#div-percentual-sub").textContent = "Informe sua renda mensal para ver o percentual.";
  }
  $("#div-saldo").textContent = reais(totalSaldo);
  $("#div-sobra").textContent = renda > 0 ? reais(renda - totalParcela) : "–";
  if (document.activeElement !== $("#renda-mensal")) {
    $("#renda-mensal").value = renda > 0 ? renda : "";
  }

  $("#lista-dividas").innerHTML = dividas.map((d) => `
    <div class="vidro item"><div class="principal">
      <div class="titulo">${esc(d.nome)}</div>
      <div class="meta">${esc(d.tipo)} · ${reais(d.parcela)}/mês · ${d.parcelas_restantes}x restantes` +
      `${d.juros_mensal ? " · " + pct(d.juros_mensal) + " a.m." : " · sem taxa informada"}` +
      `${d.vencimento ? " · vence " + esc(d.vencimento) : ""} · termina em ${mesAno(dataTermino(d))}</div></div>
      <b>${reais(saldoDe(d))}</b>
      <button class="botao perigo" data-apagar="dividas:${d.id}" type="button">Excluir</button>
    </div>`).join("") || '<div class="vidro aviso">Nenhuma dívida lançada ainda. Lance a primeira acima.</div>';

  let liberado = 0;
  const porTermino = dividas.slice().sort((a, b) => a.parcelas_restantes - b.parcelas_restantes);
  $("#div-linha-tempo").innerHTML = porTermino.map((d) => {
    liberado += d.parcela;
    const restante = totalParcela - liberado;
    return `<div class="vidro item"><div class="principal">
      <div class="titulo">${esc(d.nome)} termina em ${mesAno(dataTermino(d))}</div>
      <div class="meta">libera ${reais(d.parcela)}/mês · acumulado liberado ${reais(liberado)}/mês` +
      `${restante > 0.005 ? " · ainda faltam " + reais(restante) + "/mês em parcelas" : " · zero parcelas a partir daí"}</div></div>
    </div>`;
  }).join("") || '<div class="detalhe">Sem dívidas, sem linha do tempo.</div>';

  $("#div-avalanche").innerHTML = porAvalanche(dividas).map((d) =>
    `<li>${esc(d.nome)} <span class="porque">${d.juros_mensal ? pct(d.juros_mensal) + " a.m." : "sem taxa"} · saldo ${reais(saldoDe(d))}</span></li>`).join("");
  $("#div-neve").innerHTML = porNeve(dividas).map((d) =>
    `<li>${esc(d.nome)} <span class="porque">saldo ${reais(saldoDe(d))} · libera ${reais(d.parcela)}/mês</span></li>`).join("");

  const extra = Number($("#div-extra").value || 0);
  const estrategia = $("#div-estrategia").value;
  const semTaxa = dividas.filter((d) => !d.juros_mensal).length;
  if (!dividas.length) {
    $("#div-estrategia-nota").textContent = "Lance suas dívidas para ver as duas ordens de ataque.";
    $("#div-simulacao").innerHTML = "";
    $("#div-simulacao-nota").textContent = "";
    return;
  }
  const simAvalanche = simular(extra, "avalanche");
  const simNeve = simular(extra, "neve");
  const diferenca = simNeve.juros - simAvalanche.juros;
  $("#div-estrategia-nota").textContent =
    (diferenca > 0.005
      ? "Diferença entre as ordens: maior taxa primeiro economiza cerca de " + reais(diferenca) +
        " em juros contra menor saldo primeiro, com o mesmo extra. A bola de neve, em troca, quita a primeira dívida mais cedo e libera parcela antes."
      : "Com os valores atuais, as duas ordens custam praticamente o mesmo em juros; escolha a que te mantém motivado.") +
    (semTaxa ? " Atenção: " + semTaxa + (semTaxa === 1 ? " dívida está" : " dívidas estão") +
      " sem taxa informada, então a ordem por maior taxa pode mudar quando você preencher os juros do contrato." : "");

  const base = simular(0, estrategia);
  const com = simular(extra, estrategia);
  const dataDe = (meses) => { const a = new Date(); return mesAno(new Date(a.getFullYear(), a.getMonth() + meses - 1, 1)); };
  const cartao = (titulo, valor, detalhe) =>
    `<div class="vidro cartao"><h2>${titulo}</h2><div class="numero" style="font-size:22px">${valor}</div><div class="detalhe">${detalhe}</div></div>`;
  $("#div-simulacao").innerHTML =
    cartao("Só com as parcelas", base.quitou ? dataDe(base.meses) : "Não quita",
      base.quitou ? duracao(base.meses) + " · juros estimados de " + reais(base.juros) : "Revise taxas e parcelas.") +
    cartao("Com extra de " + reais(extra) + "/mês", com.quitou ? dataDe(com.meses) : "Não quita",
      com.quitou ? duracao(com.meses) + " · juros estimados de " + reais(com.juros) : "Aumente o extra ou renegocie.") +
    cartao("O que o extra compra",
      extra > 0 && com.quitou && base.quitou
        ? (base.meses - com.meses > 0 ? duracao(base.meses - com.meses) + " antes" : "Mesmo prazo")
        : "—",
      extra > 0 && com.quitou && base.quitou
        ? "Economia estimada de " + reais(Math.max(base.juros - com.juros, 0)) + " em juros."
        : "Informe um valor extra para ver o efeito.");
  $("#div-simulacao-nota").textContent = (!base.quitou || !com.quitou)
    ? "Com os valores atuais, alguma parcela não cobre nem os juros do mês: a dívida não quita nesse ritmo. Confira taxa e parcela, ou considere renegociar."
    : "Simulação estimada: mantém o orçamento mensal (parcelas + extra) e redireciona o valor das dívidas quitadas para a próxima da ordem escolhida.";
}

function youtubeEmbed(bruto) {
  const texto = String(bruto || "").trim();
  if (!texto) return null;
  let url = null;
  try { url = new URL(texto); } catch { /* pode ser só o ID */ }
  if (url) {
    const lista = url.searchParams.get("list");
    if (lista && /^[A-Za-z0-9_-]+$/.test(lista)) {
      return "https://www.youtube-nocookie.com/embed/videoseries?list=" + lista;
    }
    let id = url.searchParams.get("v");
    if (!id && (url.hostname.includes("youtu.be"))) id = url.pathname.slice(1);
    if (!id) {
      const m = url.pathname.match(/\/(?:embed|shorts|live)\/([A-Za-z0-9_-]{6,})/);
      if (m) id = m[1];
    }
    if (id && /^[A-Za-z0-9_-]{6,}$/.test(id)) {
      return "https://www.youtube-nocookie.com/embed/" + id;
    }
    return null;
  }
  if (/^[A-Za-z0-9_-]{6,}$/.test(texto)) {
    // ID solto: playlist costuma começar com PL, vídeo tem 11 caracteres.
    if (texto.startsWith("PL") || texto.length > 20) {
      return "https://www.youtube-nocookie.com/embed/videoseries?list=" + texto;
    }
    return "https://www.youtube-nocookie.com/embed/" + texto;
  }
  return null;
}
function desenharPlayer() {
  const embed = youtubeEmbed(dados.youtube_url);
  const caixa = $("#player-caixa");
  if (document.activeElement !== $("#youtube-url")) {
    $("#youtube-url").value = dados.youtube_url || "";
  }
  if (embed) {
    if (caixa.dataset.src !== embed) {
      caixa.dataset.src = embed;
      caixa.innerHTML = '<iframe src="' + embed + '" title="Player do YouTube" loading="lazy" ' +
        'allow="accelerometer; clipboard-write; encrypted-media; picture-in-picture" allowfullscreen></iframe>';
    }
    caixa.classList.remove("oculto");
    $("#player-vazio").classList.add("oculto");
  } else {
    caixa.classList.add("oculto");
    caixa.innerHTML = "";
    delete caixa.dataset.src;
    $("#player-vazio").classList.remove("oculto");
    $("#player-vazio").textContent = dados.youtube_url
      ? "Não reconheci esse link. Cole o endereço de um vídeo ou playlist do YouTube."
      : "Cole o link de um vídeo ou playlist do YouTube e ele fica salvo aqui. Sem autoplay: você aperta o play.";
  }
}
$("#form-youtube").addEventListener("submit", async (e) => {
  e.preventDefault();
  const valor = new FormData(e.target).get("youtube_url") || "";
  const salvo = await api("/api/configuracao", {
    method: "PUT", body: JSON.stringify({ youtube_url: valor }),
  });
  dados.youtube_url = salvo.youtube_url || "";
  desenharPlayer();
});

async function carregar() {
  const sessao = await fetch("/api/sessao").then((r) => r.json()).catch(() => null);
  if (sessao) {
    $("#modo").textContent = "banco: " + sessao.banco;
    $("#aviso-modo").textContent = sessao.banco.startsWith("memória")
      ? "Modo memória: dados de exemplo genéricos, somem ao fechar o programa. Configure DATABASE_URL para salvar no Postgres."
      : "Banco Postgres conectado: os dados ficam salvos de verdade.";
    if (sessao.login_exigido && !sessao.logado) { mostrarLogin(); return; }
    if (sessao.login_exigido) $("#sair").classList.remove("oculto");
  }
  const [tarefas, estudos, vagas, financas, dividas, configuracao] = await Promise.all([
    api("/api/tarefas"), api("/api/estudos"), api("/api/vagas"), api("/api/financas"),
    api("/api/dividas"), api("/api/configuracao"),
  ]);
  dados = { tarefas, estudos, vagas, financas, dividas, renda_mensal: configuracao.renda_mensal || 0, youtube_url: configuracao.youtube_url || "" };
  desenhar();
  desenharDividas();
  desenharPlayer();
}

document.body.addEventListener("click", async (e) => {
  const apagar = e.target.closest("[data-apagar]");
  if (apagar) {
    const [colecao, id] = apagar.dataset.apagar.split(":");
    await api(`/api/${colecao}/${id}`, { method: "DELETE" });
    carregar();
  }
});
document.body.addEventListener("change", async (e) => {
  const caixa = e.target.closest("[data-feita]");
  if (caixa) {
    await api(`/api/tarefas/${caixa.dataset.feita}`, {
      method: "PATCH", body: JSON.stringify({ feita: caixa.checked }),
    });
    carregar();
  }
});

function ligarFormulario(id, colecao, montar) {
  $(id).addEventListener("submit", async (e) => {
    e.preventDefault();
    const f = new FormData(e.target);
    await api(`/api/${colecao}`, { method: "POST", body: JSON.stringify(montar(f)) });
    e.target.reset();
    carregar();
  });
}
const ouNulo = (v) => (v ? v : null);
ligarFormulario("#form-tarefa", "tarefas", (f) => ({ titulo: f.get("titulo"), prazo: ouNulo(f.get("prazo")) }));
ligarFormulario("#form-estudo", "estudos", (f) => ({ tema: f.get("tema"), minutos: Number(f.get("minutos")), data: ouNulo(f.get("data")) }));
ligarFormulario("#form-vaga", "vagas", (f) => ({ empresa: f.get("empresa"), cargo: f.get("cargo"), status: f.get("status"), prazo: ouNulo(f.get("prazo")) }));
ligarFormulario("#form-financa", "financas", (f) => ({ descricao: f.get("descricao"), tipo: f.get("tipo"), valor: Number(f.get("valor")), vencimento: ouNulo(f.get("vencimento")) }));
ligarFormulario("#form-divida", "dividas", (f) => ({
  nome: f.get("nome"), tipo: f.get("tipo"), parcela: Number(f.get("parcela")),
  parcelas_restantes: Number(f.get("parcelas_restantes")),
  juros_mensal: f.get("juros_mensal") ? Number(f.get("juros_mensal")) : null,
  vencimento: ouNulo(f.get("vencimento")),
}));
$("#form-renda").addEventListener("submit", async (e) => {
  e.preventDefault();
  await api("/api/configuracao", {
    method: "PUT",
    body: JSON.stringify({ renda_mensal: Number(new FormData(e.target).get("renda_mensal") || 0) }),
  });
  carregar();
});
$("#div-extra").addEventListener("input", desenharDividas);
$("#div-estrategia").addEventListener("change", desenharDividas);

carregar().catch(() => {});
</script>
</body>
</html>
"###;
