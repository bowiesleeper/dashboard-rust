# Changelog — Dashboard do Marcio (Rust)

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
