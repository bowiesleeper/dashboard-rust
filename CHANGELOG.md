# Changelog — Dashboard do Marcio (Rust)

## v0.2.1 — 15/12/2026

- **Mini-player persistente**: o cartão do player do YouTube saiu de
  dentro da aba Hoje e passou a viver fora das seções das abas. Ao
  trocar de aba, ele encolhe para um mini-player fixo no canto inferior
  e o vídeo **continua tocando sem reiniciar** (o iframe nunca é
  destruído, movido nem recriado; só muda tamanho e posição via CSS).
  Ao voltar para Hoje, expande de novo no mesmo ponto do vídeo.
  Botões **Expandir** (volta para Hoje) e **Fechar** (para o vídeo e
  esconde o mini-player; ele volta pausado ao retornar para Hoje) no
  mini-player. Sem autoplay com som ao carregar, como antes.
  Limite honesto: fechar a página ou a aba do navegador para o vídeo,
  como em qualquer site.
- **Links rápidos só com ícones**: menores, enfileirados de ladinho,
  sem nome visível; ícones SVG desenhados à mão nas cores das marcas
  (Netflix, YouTube, Spotify, Discord, GitHub, LinkedIn, Cisco,
  Gmail), sem imagens externas nem biblioteca. O nome fica no
  `title`/`aria-label` (tooltip e acessibilidade).
- **Aurora corrigida**: ela já existe — é a gatinha laranja e gorda do
  Marcio; o texto do cartão não trata mais ela como futura/imaginada.
- **Importar consignados** na aba Dívidas, por colagem: uma linha por
  contrato no formato `nome;parcela;parcelas restantes;taxa % a.m.`
  (taxa opcional, tipo opcional como 5º campo; aceita vírgula decimal
  e R$). Linhas iguais às já cadastradas são puladas, sem duplicar.
  A referência da importação fica visível na tela (projeção a partir
  de nov./2026, parcelas restantes contadas presumindo outubro/2026
  já descontado) para conferir/ajustar, junto do total restante a
  descontar (parcelas × valor; não é saldo de quitação).
- **Painel Salário e produção**: salário base, produção (cenário),
  INSS de referência, PAT e vale-alimentação editáveis e salvos no
  banco (`configuracoes`), com líquido estimado sem e com produção
  (descontando INSS, PAT e os consignados lançados; vale separado) e
  projeção do líquido quando cada consignado termina e libera valor.
- **Seed por variável de ambiente** para os valores reais não irem
  para o código-fonte público: `SEED_DIVIDAS_JSON` (lista de dívidas)
  e `SEED_CONFIG_JSON` (salário/produção/renda), lidas uma vez na
  subida. Idempotente: o hash do JSON aplicado fica gravado no banco;
  subir de novo com o mesmo JSON não duplica nem ressuscita dívida
  apagada. Se o JSON mudar, só entram itens ainda inexistentes.

## v0.2.0 — 15/12/2026

- **Aba Dívidas**: o Organizador de Dívidas e Consignados dentro do
  dashboard, salvo no banco (tabela `dividas`, criada sozinha na subida;
  em modo memória, exemplos genéricos).
- CRUD de dívidas (nome, tipo, parcela, parcelas restantes, juros mensal
  opcional, vencimento opcional) e renda mensal editável e salva
  (tabela `configuracoes`).
- Cálculos na tela: parcelas/mês, % da renda comprometido com barra,
  saldo devedor estimado (valor presente), sobra do mês, linha do tempo
  de término com quanto libera por mês, ordens de ataque maior taxa
  (avalanche) × menor saldo (bola de neve) com a diferença em juros
  explicada, e simulação de quitação com extra mensal.
- **Login com trava**: 5 senhas erradas bloqueiam o login por 5 minutos
  (por IP, em memória), atraso progressivo entre tentativas
  (200ms → 3,2s) e comparação de senha em tempo constante.
- **Player do YouTube** na aba Hoje: campo para colar link/ID de vídeo
  ou playlist, salvo na configuração (`configuracoes_texto`), embutido
  via youtube-nocookie, sem autoplay.
- **Links rápidos**: Netflix, YouTube, Spotify, Discord, GitHub,
  LinkedIn, Cisco NetAcad e Gmail.
- **Toques pessoais** na aba Hoje: Detective Conan, Aurora (a gata
  laranja), filosofia e redes/CCST.
- Visual mais bonito no Estilo Marcio: brilho azul no fundo, título em
  degradê, cartões e links com leve elevação ao passar o mouse.
- Novas rotas: CRUD `/api/dividas` e `GET/PUT /api/configuracao`
  (renda mensal + link do YouTube).

## v0.1.0 — 15/12/2026

- Esqueleto em Rust: Axum + Tokio + sqlx (Postgres), página embutida no
  binário, interface em pt-BR no Estilo Marcio (tema escuro azul/cinza,
  opção clara, Liquid Glass).
- Abas Hoje, Estudos, Vagas, Finanças, Tarefas e Novidades, com
  indicadores e CRUD (adicionar, marcar tarefa feita, excluir).
- Rotas: `GET /`, `GET /health`, `POST /login`, `POST /logout`,
  `GET /api/sessao` e CRUD JSON em `/api/tarefas`, `/api/estudos`,
  `/api/vagas` e `/api/financas`.
- Sem `DATABASE_URL`: modo memória com dados de exemplo genéricos, para
  ver rodando sem configurar nada (os dados somem ao fechar).
- Com `DATABASE_URL`: Postgres de verdade via sqlx; as tabelas são
  criadas sozinhas a partir de `migrations/001_schema.sql`.
- Login de usuário único: senha via `DASHBOARD_PASSWORD` + cookie de
  sessão HttpOnly. Sem a variável, abre direto (só para teste local).
