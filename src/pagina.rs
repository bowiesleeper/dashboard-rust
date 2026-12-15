//! Página do dashboard embutida no binário (HTML + CSS + JS em um texto só).
//! Estilo Marcio: tema escuro azul/cinza com opção clara, Liquid Glass,
//! abas Hoje/Estudos/Vagas/Finanças/Tarefas/Novidades, pt-BR.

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
    background:linear-gradient(160deg,var(--fundo-1),var(--fundo-2));
    padding:20px 16px 96px;
  }
  .topo{max-width:880px;margin:0 auto 16px;display:flex;align-items:center;gap:12px;flex-wrap:wrap}
  .topo h1{font-size:22px;margin:0;font-weight:650}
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
  .cartao{padding:16px}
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
  <div class="sub">Versão em Rust (Axum + sqlx) · esqueleto v0.1.0</div>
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
  if (r.status === 401) { mostrarLogin(); throw new Error("login necessário"); }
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
  } catch { $("#login-erro").textContent = "Senha incorreta."; }
});
$("#sair").onclick = async () => { await fetch("/logout", { method: "POST" }); location.reload(); };

let dados = { tarefas: [], estudos: [], vagas: [], financas: [] };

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
  [dados.tarefas, dados.estudos, dados.vagas, dados.financas] = await Promise.all([
    api("/api/tarefas"), api("/api/estudos"), api("/api/vagas"), api("/api/financas"),
  ]);
  desenhar();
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

carregar().catch(() => {});
</script>
</body>
</html>
"###;
