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
  .links{display:flex;flex-wrap:wrap;gap:10px}
  .links a{
    width:48px;height:48px;display:grid;place-items:center;border-radius:14px;
    border:1px solid var(--borda);background:var(--vidro);color:var(--texto);
    text-decoration:none;transition:transform .15s ease,border-color .15s ease;
  }
  .links a:hover{transform:translateY(-2px);border-color:rgba(56,189,248,.55)}
  .links svg{width:26px;height:26px;display:block}
  .player{position:relative;width:100%;aspect-ratio:16/9;border-radius:14px;overflow:hidden;background:#000}
  .player iframe{position:absolute;inset:0;width:100%;height:100%;border:0}
  /* Mini-player persistente: o cartão do player vive FORA das seções das
     abas, então trocar de aba nunca destrói nem recria o iframe; ele só
     encolhe para o canto (body.miniplayer) e o vídeo continua tocando. */
  #cartao-player{transition:box-shadow .2s ease}
  .player-acoes{display:none}
  body.miniplayer #cartao-player{
    position:fixed;right:16px;bottom:96px;z-index:15;
    width:min(320px,calc(100vw - 32px));padding:10px;
    box-shadow:0 18px 44px rgba(0,0,0,.38), inset 0 1px 0 rgba(255,255,255,.14);
  }
  body.miniplayer #cartao-player h2,
  body.miniplayer #form-youtube,
  body.miniplayer #player-vazio{display:none}
  body.miniplayer .player-acoes{
    display:flex;align-items:center;gap:8px;margin-bottom:8px;
    font-size:12px;font-weight:700;text-transform:uppercase;letter-spacing:.06em;color:var(--texto-2);
  }
  .player-acoes .botao{padding:4px 10px;font-size:12px;border-radius:999px}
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
  input,select,textarea{
    width:100%;padding:10px 12px;border-radius:12px;border:1px solid var(--borda);
    background:var(--vidro);color:var(--texto);font-size:14px;font-family:inherit;
  }
  textarea{resize:vertical;min-height:96px}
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
  <div class="sub">Versão em Rust (Axum + sqlx) · v0.2.1</div>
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

  <!-- Player fora das seções das abas: trocar de aba não destrói o iframe,
       ele só encolhe para o canto e a musiquinha continua tocando. -->
  <div class="vidro cartao" id="cartao-player">
    <div class="player-acoes">
      <span>Musiquinha</span>
      <div class="espaco"></div>
      <button class="botao" id="player-expandir" type="button">Expandir</button>
      <button class="botao perigo" id="player-fechar" type="button">Fechar</button>
    </div>
    <h2>Musiquinha</h2>
    <div class="player oculto" id="player-caixa"></div>
    <div class="detalhe" id="player-vazio">Cole o link de um vídeo ou playlist do YouTube e ele fica salvo aqui. Sem autoplay: você aperta o play. Ao trocar de aba, ele encolhe para o canto e continua tocando.</div>
    <form id="form-youtube" style="display:grid;gap:10px;margin-top:12px">
      <div class="campos">
        <input name="youtube_url" id="youtube-url" placeholder="Link ou ID do vídeo/playlist do YouTube">
      </div>
      <button class="botao primario" type="submit">Salvar no player</button>
    </form>
  </div>

  <section data-aba="hoje">
    <div class="vidro cartao">
      <h2>Links rápidos</h2>
      <div class="links" style="margin-top:10px">
        <a href="https://www.netflix.com" target="_blank" rel="noopener" title="Netflix" aria-label="Netflix">
          <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6.5 2.5v19l4-1.1V8.6l3.6 12.6 3.4-.9V1.3l-4 1.1v10.9L9.9 1.4z" fill="#E50914"/></svg></a>
        <a href="https://www.youtube.com" target="_blank" rel="noopener" title="YouTube" aria-label="YouTube">
          <svg viewBox="0 0 24 24" aria-hidden="true"><rect x="1.5" y="5" width="21" height="14" rx="4" fill="#FF0000"/><path d="M10 9.2v5.6L15 12z" fill="#fff"/></svg></a>
        <a href="https://open.spotify.com" target="_blank" rel="noopener" title="Spotify" aria-label="Spotify">
          <svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="10" fill="#1DB954"/><path d="M7 9.6c3.2-1 6.8-.8 9.8.7M7.4 12.6c2.7-.8 5.7-.6 8.2.6M7.8 15.4c2.2-.6 4.6-.5 6.7.5" stroke="#0b1220" stroke-width="1.7" fill="none" stroke-linecap="round"/></svg></a>
        <a href="https://discord.com/app" target="_blank" rel="noopener" title="Discord" aria-label="Discord">
          <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M5.2 5.6C7.3 4.6 9.6 4 12 4s4.7.6 6.8 1.6c1.4 2.1 2.2 4.7 2.2 7.4 0 .9-.1 1.8-.3 2.7-1.7 1.3-3.4 2.1-5 2.5l-.8-1.4c.6-.2 1.1-.5 1.6-.8-.4.2-.9.3-1.3.4-2.1.3-4.3.3-6.4 0-.4-.1-.9-.2-1.3-.4.5.3 1 .6 1.6.8l-.8 1.4c-1.6-.4-3.3-1.2-5-2.5C3.1 14.8 3 13.9 3 13c0-2.7.8-5.3 2.2-7.4z" fill="#5865F2"/><circle cx="8.6" cy="12.4" r="1.5" fill="#fff"/><circle cx="15.4" cy="12.4" r="1.5" fill="#fff"/></svg></a>
        <a href="https://github.com/bowiesleeper" target="_blank" rel="noopener" title="GitHub" aria-label="GitHub">
          <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 2.5a9.5 9.5 0 0 0-3 18.5c.5.1.7-.2.7-.5v-1.7c-2.8.6-3.4-1.2-3.4-1.2-.5-1.2-1.1-1.5-1.1-1.5-.9-.6.1-.6.1-.6 1 .1 1.5 1 1.5 1 .9 1.6 2.4 1.1 3 .9.1-.7.4-1.1.6-1.4-2.2-.3-4.6-1.1-4.6-5 0-1.1.4-2 1-2.7-.1-.3-.4-1.3.1-2.7 0 0 .8-.3 2.7 1a9.4 9.4 0 0 1 5 0c1.9-1.3 2.7-1 2.7-1 .5 1.4.2 2.4.1 2.7.6.7 1 1.6 1 2.7 0 3.9-2.4 4.7-4.6 5 .4.3.7.9.7 1.9v2.8c0 .3.2.6.7.5A9.5 9.5 0 0 0 12 2.5z" fill="currentColor"/></svg></a>
        <a href="https://www.linkedin.com/in/marcio-gustavo-da-silva-b5835825a/" target="_blank" rel="noopener" title="LinkedIn" aria-label="LinkedIn">
          <svg viewBox="0 0 24 24" aria-hidden="true"><rect x="2" y="2" width="20" height="20" rx="4" fill="#0A66C2"/><circle cx="7.2" cy="7.4" r="1.6" fill="#fff"/><rect x="5.7" y="10" width="3" height="8" fill="#fff"/><path d="M11 18v-8h2.9v1.2c.5-.8 1.4-1.4 2.6-1.4 2 0 3.3 1.3 3.3 4V18h-3v-3.8c0-1.1-.4-1.8-1.3-1.8-1 0-1.5.7-1.5 1.8V18z" fill="#fff"/></svg></a>
        <a href="https://www.netacad.com/pt/courses/networking-basics" target="_blank" rel="noopener" title="Cisco NetAcad" aria-label="Cisco NetAcad">
          <svg viewBox="0 0 24 24" aria-hidden="true"><g fill="#1BA0D7"><rect x="2.6" y="8.5" width="1.9" height="4" rx=".9"/><rect x="6" y="5.5" width="1.9" height="7" rx=".9"/><rect x="9.4" y="2.8" width="1.9" height="9.7" rx=".9"/><rect x="12.8" y="2.8" width="1.9" height="9.7" rx=".9"/><rect x="16.2" y="5.5" width="1.9" height="7" rx=".9"/><rect x="19.6" y="8.5" width="1.9" height="4" rx=".9"/><rect x="2.6" y="14.8" width="1.9" height="3.4" rx=".9"/><rect x="6" y="14.8" width="1.9" height="6" rx=".9"/><rect x="9.4" y="14.8" width="1.9" height="8.4" rx=".9"/><rect x="12.8" y="14.8" width="1.9" height="8.4" rx=".9"/><rect x="16.2" y="14.8" width="1.9" height="6" rx=".9"/><rect x="19.6" y="14.8" width="1.9" height="3.4" rx=".9"/></g></svg></a>
        <a href="https://mail.google.com" target="_blank" rel="noopener" title="Gmail" aria-label="Gmail">
          <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M3 6.5A2.5 2.5 0 0 1 5.5 4H6v13H3z" fill="#4285F4"/><path d="M21 6.5A2.5 2.5 0 0 0 18.5 4H18v13h3z" fill="#34A853"/><path d="M6 5.2 12 10l6-4.8V4H6z" fill="#EA4335"/><path d="M6 17h12v2.5A1.5 1.5 0 0 1 16.5 21h-9A1.5 1.5 0 0 1 6 19.5z" fill="#FBBC04"/><path d="M6 8.4 12 13l6-4.6V17H6z" fill="#f1f5f9"/></svg></a>
      </div>
    </div>
    <div style="height:14px"></div>
    <div class="toques">
      <div class="vidro toque"><div class="rotulo">Detective Conan</div>
        <p>Um caso de cada vez, uma pista de cada vez. A verdade aparece para quem observa com calma.</p></div>
      <div class="vidro toque"><div class="rotulo">Aurora</div>
        <p>A gatinha laranja e gorda do Marcio, fiscal oficial dos estudos e dona da casa.</p></div>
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
    <div class="vidro aviso">Referência da importação dos consignados: projeção a partir de nov./2026, com as parcelas restantes contadas presumindo outubro/2026 já descontado. Confira e ajuste as parcelas restantes se o desconto já tiver avançado.</div>
    <div style="height:14px"></div>
    <div class="grade">
      <div class="vidro cartao"><h2>Parcelas por mês</h2><div class="numero" id="div-parcelas">–</div><div class="detalhe" id="div-parcelas-sub"></div></div>
      <div class="vidro cartao"><h2>Renda comprometida</h2><div class="numero" id="div-percentual">–</div><div class="barra"><div id="div-barra" style="width:0%"></div></div><div class="detalhe" id="div-percentual-sub"></div></div>
      <div class="vidro cartao"><h2>Saldo devedor estimado</h2><div class="numero" id="div-saldo">–</div><div class="detalhe" id="div-saldo-sub">valor presente das parcelas restantes</div></div>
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
    <form class="vidro adicionar" id="form-salario">
      <h2>Salário e produção</h2>
      <div class="detalhe">Valores editáveis, salvos no seu banco. O líquido desconta INSS, PAT e os consignados lançados; o vale-alimentação fica separado.</div>
      <div class="campos">
        <input name="salario_base" id="sal-base" type="number" min="0" step="0.01" placeholder="Salário base em R$">
        <input name="producao" id="sal-producao" type="number" min="0" step="0.01" placeholder="Produção (cenário) em R$">
        <input name="inss" id="sal-inss" type="number" min="0" step="0.01" placeholder="INSS de referência em R$">
        <input name="pat" id="sal-pat" type="number" min="0" step="0.01" placeholder="PAT em R$">
        <input name="vale_alimentacao" id="sal-vale" type="number" min="0" step="0.01" placeholder="Vale-alimentação em R$">
      </div>
      <button class="botao primario" type="submit">Salvar salário</button>
      <div class="grade" id="sal-resultado"></div>
      <div class="detalhe" id="sal-nota"></div>
      <div class="lista" id="sal-projecao"></div>
    </form>
    <div style="height:14px"></div>
    <div class="vidro adicionar" style="display:grid;gap:10px">
      <h2 style="margin:0;font-size:15px">Importar consignados (colar)</h2>
      <div class="detalhe">Uma linha por contrato: <b>nome;parcela;parcelas restantes;taxa % ao mês</b> (taxa opcional; tipo opcional como 5º campo, padrão consignado). Aceita vírgula decimal e R$. Linhas já existentes iguais são puladas, sem duplicar.</div>
      <textarea id="importacao-texto" placeholder="Consignado exemplo;250,00;12;1,50&#10;Outro exemplo;120,00;8;2,00"></textarea>
      <button class="botao primario" id="importacao-botao" type="button">Importar consignados</button>
      <div class="detalhe" id="importacao-resultado"></div>
    </div>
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
        <li><b>v0.2.1</b> — <b>mini-player persistente</b>: ao trocar de aba, a musiquinha encolhe para o canto e continua tocando, sem reiniciar; ao voltar para Hoje, expande de novo. Botões Expandir e Fechar no mini-player. Fechar a página ou a aba do navegador para o vídeo, como em qualquer site.</li>
        <li>Links rápidos só com ícones, menores e de ladinho, sem nome visível (o nome aparece ao passar o mouse).</li>
        <li>Aurora corrigida: ela já existe, é a gatinha laranja e gorda do Marcio.</li>
        <li><b>Importar consignados</b> na aba Dívidas: cole linhas <b>nome;parcela;parcelas restantes;taxa</b> e elas entram no banco sem duplicar as iguais. Referência da importação visível na tela (projeção a partir de nov./2026, outubro/2026 já descontado) e total restante a descontar.</li>
        <li><b>Painel Salário e produção</b>: base, produção, INSS, PAT e vale editáveis e salvos no banco, com líquido estimado sem/com produção e projeção do líquido quando cada consignado termina.</li>
        <li>Seed por variável de ambiente (<b>SEED_DIVIDAS_JSON</b>/<b>SEED_CONFIG_JSON</b>) para semear valores reais só no Render, sem ir para o código público; idempotente, não duplica a cada subida.</li>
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

let abaAtual = "hoje";
let playerFechado = false;
function irParaAba(nome) {
  abaAtual = nome;
  document.querySelectorAll("#abas button").forEach((b) =>
    b.classList.toggle("ativa", b.dataset.ir === nome));
  document.querySelectorAll("section[data-aba]").forEach((s) =>
    s.classList.toggle("oculto", s.dataset.aba !== nome));
  // Voltou para Hoje depois de fechar o mini-player: recria o player
  // pausado (sem autoplay), pronto para apertar o play.
  if (nome === "hoje" && playerFechado) {
    playerFechado = false;
    desenharPlayer();
  }
  atualizarMiniPlayer();
}
$("#abas").addEventListener("click", (e) => {
  const botao = e.target.closest("button[data-ir]");
  if (botao) irParaAba(botao.dataset.ir);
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

let dados = { tarefas: [], estudos: [], vagas: [], financas: [], dividas: [], renda_mensal: 0, youtube_url: "",
  salario_base: 0, producao: 0, inss: 0, pat: 0, vale_alimentacao: 0 };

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
  const totalRestante = dividas.reduce((s, d) => s + d.parcela * d.parcelas_restantes, 0);
  $("#div-saldo-sub").textContent = dividas.length
    ? "valor presente das parcelas restantes · total restante a descontar " +
      reais(totalRestante) + " (parcelas × valor; não é saldo de quitação)"
    : "valor presente das parcelas restantes";
  desenharSalario();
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

function calcularSalario(cfg, consignadosMes) {
  const semProducao = cfg.salario_base - cfg.inss - cfg.pat - consignadosMes;
  return {
    consignadosMes,
    semProducao,
    comProducao: semProducao + cfg.producao,
    vale: cfg.vale_alimentacao,
  };
}
function desenharSalario() {
  const cfg = {
    salario_base: dados.salario_base || 0, producao: dados.producao || 0,
    inss: dados.inss || 0, pat: dados.pat || 0, vale_alimentacao: dados.vale_alimentacao || 0,
  };
  const campos = [["#sal-base", cfg.salario_base], ["#sal-producao", cfg.producao],
    ["#sal-inss", cfg.inss], ["#sal-pat", cfg.pat], ["#sal-vale", cfg.vale_alimentacao]];
  campos.forEach(([sel, valor]) => {
    if (document.activeElement !== $(sel)) $(sel).value = valor > 0 ? valor : "";
  });
  const consignados = dados.dividas.filter((d) => d.tipo === "consignado");
  const totalConsignados = consignados.reduce((s, d) => s + d.parcela, 0);
  const sal = calcularSalario(cfg, totalConsignados);
  const cartao = (titulo, valor, detalhe) =>
    `<div class="vidro cartao"><h2>${titulo}</h2><div class="numero" style="font-size:22px">${valor}</div><div class="detalhe">${detalhe}</div></div>`;
  $("#sal-resultado").innerHTML = cfg.salario_base > 0
    ? cartao("Líquido sem produção", reais(sal.semProducao),
        "base − INSS − PAT − consignados (" + reais(totalConsignados) + "/mês)") +
      cartao("Líquido com produção", reais(sal.comProducao),
        "cenário com produção de " + reais(cfg.producao)) +
      cartao("Vale-alimentação", reais(sal.vale), "separado do líquido, como benefício")
    : '<div class="detalhe">Preencha o salário base para ver o líquido estimado sem e com produção.</div>';
  $("#sal-nota").textContent = cfg.salario_base > 0
    ? "Estimativa com o INSS de referência informado; a produção pode mudar o desconto real de INSS no contracheque."
    : "";
  let liberado = 0;
  const porTermino = consignados.slice().sort((a, b) => a.parcelas_restantes - b.parcelas_restantes);
  $("#sal-projecao").innerHTML = cfg.salario_base > 0 && porTermino.length
    ? porTermino.map((d) => {
        liberado += d.parcela;
        const restante = totalConsignados - liberado;
        const futuro = calcularSalario(cfg, restante);
        return `<div class="vidro item"><div class="principal">
          <div class="titulo">Quando ${esc(d.nome)} termina (${mesAno(dataTermino(d))}, faltam ${d.parcelas_restantes}x)</div>
          <div class="meta">libera ${reais(d.parcela)}/mês · líquido estimado ${reais(futuro.semProducao)} sem produção, ${reais(futuro.comProducao)} com produção</div></div>
        </div>`;
      }).join("")
    : "";
}

function numeroBR(texto) {
  let t = String(texto ?? "").trim().replace(/R\$/gi, "").replace(/\s+/g, "").replace(/%$/, "");
  if (!t) return NaN;
  if (t.includes(",")) t = t.replace(/\./g, "").replace(",", ".");
  return Number(t);
}
function analisarImportacao(texto) {
  const itens = [], erros = [];
  String(texto || "").split(/\r?\n/).forEach((linha, i) => {
    const limpa = linha.trim();
    if (!limpa || limpa.startsWith("#")) return;
    const campos = limpa.split(/[;\t|]/).map((c) => c.trim());
    const [nome, parcelaTxt, restantesTxt, taxaTxt, tipoTxt] = campos;
    const parcela = numeroBR(parcelaTxt);
    const restantes = Number(restantesTxt);
    const taxa = taxaTxt ? numeroBR(taxaTxt) : null;
    if (!nome || !(parcela > 0) || !Number.isInteger(restantes) || restantes < 1 || restantes > 600 ||
        (taxa !== null && !(taxa >= 0 && taxa <= 100))) {
      erros.push("linha " + (i + 1));
      return;
    }
    itens.push({ nome, tipo: tipoTxt || "consignado", parcela,
      parcelas_restantes: restantes, juros_mensal: taxa, vencimento: null });
  });
  return { itens, erros };
}
$("#importacao-botao").addEventListener("click", async () => {
  const { itens, erros } = analisarImportacao($("#importacao-texto").value);
  const resultado = $("#importacao-resultado");
  if (!itens.length) {
    resultado.textContent = erros.length
      ? "Nenhuma linha válida. Confira o formato nas linhas: " + erros.join(", ") + "."
      : "Cole pelo menos uma linha para importar.";
    return;
  }
  const igual = (a, b) => a.nome === b.nome && a.tipo === b.tipo &&
    Math.abs(a.parcela - b.parcela) < 0.005 &&
    a.parcelas_restantes === b.parcelas_restantes &&
    (a.juros_mensal ?? null) === (b.juros_mensal ?? null);
  let importadas = 0, puladas = 0;
  for (const item of itens) {
    if (dados.dividas.some((d) => igual(d, item))) { puladas++; continue; }
    const criada = await api("/api/dividas", { method: "POST", body: JSON.stringify(item) });
    dados.dividas.push(criada);
    importadas++;
  }
  resultado.textContent = importadas + " importada(s), " + puladas +
    " pulada(s) por já existir igual" +
    (erros.length ? "; linhas inválidas: " + erros.join(", ") : "") + ".";
  if (importadas) carregar();
});
$("#form-salario").addEventListener("submit", async (e) => {
  e.preventDefault();
  const f = new FormData(e.target);
  await api("/api/configuracao", {
    method: "PUT",
    body: JSON.stringify({
      salario_base: Number(f.get("salario_base") || 0),
      producao: Number(f.get("producao") || 0),
      inss: Number(f.get("inss") || 0),
      pat: Number(f.get("pat") || 0),
      vale_alimentacao: Number(f.get("vale_alimentacao") || 0),
    }),
  });
  carregar();
});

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
      : "Cole o link de um vídeo ou playlist do YouTube e ele fica salvo aqui. Sem autoplay: você aperta o play. Ao trocar de aba, ele encolhe para o canto e continua tocando.";
  }
  atualizarMiniPlayer();
}
// O cartão do player fica fora das seções das abas e o iframe nunca é
// movido nem recriado na troca de aba: só muda o tamanho/posição via CSS,
// então o vídeo continua tocando. Fechar a página/aba do navegador para
// o vídeo, como em qualquer site.
function atualizarMiniPlayer() {
  const temVideo = !!$("#player-caixa iframe");
  const mini = abaAtual !== "hoje" && temVideo && !playerFechado;
  document.body.classList.toggle("miniplayer", mini);
  $("#cartao-player").classList.toggle("oculto", abaAtual !== "hoje" && !mini);
}
$("#player-expandir").addEventListener("click", () => irParaAba("hoje"));
$("#player-fechar").addEventListener("click", () => {
  // Fechar para o vídeo de verdade (remove o iframe) e esconde o cartão;
  // ele volta pausado ao retornar para a aba Hoje.
  playerFechado = true;
  const caixa = $("#player-caixa");
  caixa.innerHTML = "";
  delete caixa.dataset.src;
  atualizarMiniPlayer();
});
$("#form-youtube").addEventListener("submit", async (e) => {
  e.preventDefault();
  const valor = new FormData(e.target).get("youtube_url") || "";
  const salvo = await api("/api/configuracao", {
    method: "PUT", body: JSON.stringify({ youtube_url: valor }),
  });
  dados.youtube_url = salvo.youtube_url || "";
  playerFechado = false;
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
  dados = { tarefas, estudos, vagas, financas, dividas, renda_mensal: configuracao.renda_mensal || 0, youtube_url: configuracao.youtube_url || "",
    salario_base: configuracao.salario_base || 0, producao: configuracao.producao || 0,
    inss: configuracao.inss || 0, pat: configuracao.pat || 0,
    vale_alimentacao: configuracao.vale_alimentacao || 0 };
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
