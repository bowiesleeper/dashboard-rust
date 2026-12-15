# Changelog — Dashboard do Marcio (Rust)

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
