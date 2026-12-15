# Dashboard do Marcio — versão em Rust

Esqueleto de estudo e portfólio: um programa só, em Rust, serve a página,
cuida do login e salva tudo no banco. Stack: **Axum** (web) + **Tokio**
(assíncrono) + **sqlx** (Postgres). A página vai embutida no binário
(`src/pagina.rs`), no Estilo Marcio, em pt-BR.

## Rodar local (do jeito mais rápido)

Pré-requisito: Rust instalado ([rustup.rs](https://rustup.rs)).

```bash
cd dashboard-rust
cargo run
```

Abra <http://localhost:3000>. Sem configurar nada, ele roda em **modo
memória** com dados de exemplo genéricos — dá para clicar, adicionar e
excluir, mas os dados somem quando o programa fecha. É o modo de "ver
rodando".

Variáveis de ambiente:

| Variável | Para quê |
|---|---|
| `PORT` | Porta do servidor (padrão: 3000). O Render define sozinho. |
| `DATABASE_URL` | Conexão Postgres. Sem ela, modo memória. |
| `DASHBOARD_PASSWORD` | Senha do login. Sem ela, abre direto (só local). |

Exemplo com senha:

```bash
DASHBOARD_PASSWORD=minha-senha cargo run
```

## Ligar no Postgres do Supabase (salvar de verdade)

1. Crie um projeto grátis no [Supabase](https://supabase.com).
2. No painel do projeto: **Project Settings → Database → Connection
   string** e copie a URI (formato
   `postgresql://postgres:SENHA@db.xxxx.supabase.co:5432/postgres`).
   Se a conexão direta não funcionar na sua rede, use a string do
   **pooler** (porta 6543) que o painel também mostra.
3. Rode apontando para ela:

```bash
DATABASE_URL="postgresql://postgres:SENHA@db.xxxx.supabase.co:5432/postgres" \
DASHBOARD_PASSWORD=minha-senha \
cargo run
```

As tabelas (`tarefas`, `estudos`, `vagas`, `financas`) são criadas
sozinhas na primeira subida, a partir de `migrations/001_schema.sql`.
Se preferir, cole esse arquivo no SQL Editor do Supabase e clique em Run.

> A `DATABASE_URL` contém a senha do banco: nunca coloque no código nem
> suba para o GitHub. Ela vive só em variável de ambiente.

## Hospedar no Render (Rust) + Supabase (banco)

O plano: o programa em Rust roda no Render e o banco fica no Postgres do
Supabase, que não expira. O Postgres grátis do próprio Render expira em
30 dias, por isso ele não entra no desenho.

1. Suba esta pasta para um repositório no GitHub.
2. No [Render](https://render.com): **New → Web Service**, conecte o
   repositório. Ambiente: **Rust** (se não detectar, use Docker ou
   defina os comandos abaixo).
   - Build command: `cargo build --release`
   - Start command: `./target/release/dashboard-marcio`
3. Em **Environment**, adicione `DATABASE_URL` (a do Supabase) e
   `DASHBOARD_PASSWORD` (sua senha). Não precisa definir `PORT`; o
   Render injeta.
4. Deploy. Você ganha um endereço `*.onrender.com` com HTTPS.

**Aviso honesto do plano grátis:** o Render free **dorme depois de 15
minutos** sem acesso e demora cerca de 1 minuto para acordar na primeira
abertura. Os dados não somem (estão no Supabase), só a primeira página
do dia vem devagar. Domínio `.dev` é opcional e pago depois; liga em
Settings → Custom Domains.

## Login — limites honestos

Isto é um esqueleto de estudo, não produção endurecida:

- Usuário único, senha comparada em texto puro a partir da variável de
  ambiente (o plano previa argon2 com hash guardado; fica para a fase
  do login de verdade).
- Sessões ficam na memória do programa: reiniciou o servidor, todo mundo
  precisa logar de novo. Sem expiração além do cookie de 7 dias.
- Sem proteção contra força bruta no `/login` — use uma senha longa e
  única, e conte com o HTTPS do Render.
- Sem `DASHBOARD_PASSWORD`, não há login nenhum. Nunca hospede assim.

## Rotas

| Rota | O que faz |
|---|---|
| `GET /` | Página do dashboard |
| `GET /health` | `{ "status": "ok", "versao": "0.1.0" }` |
| `POST /login` | `{ "senha": "..." }` → cookie de sessão |
| `POST /logout` | Encerra a sessão |
| `GET /api/sessao` | Se está logado, se login é exigido e qual banco |
| `GET/POST /api/tarefas` · `PATCH/DELETE /api/tarefas/{id}` | CRUD de tarefas |
| `GET/POST /api/estudos` · `DELETE /api/estudos/{id}` | CRUD de estudos |
| `GET/POST /api/vagas` · `PATCH/DELETE /api/vagas/{id}` | CRUD de vagas |
| `GET/POST /api/financas` · `DELETE /api/financas/{id}` | CRUD de finanças |

## Estrutura

```
dashboard-rust/
├── Cargo.toml
├── src/
│   ├── main.rs      # rotas, login, CRUD, modos memória/Postgres
│   └── pagina.rs    # página embutida (HTML+CSS+JS, Estilo Marcio)
├── migrations/
│   └── 001_schema.sql
├── CHANGELOG.md
└── README.md
```

## Próximos passos sugeridos

1. Subir a versão pronta (HTML + Supabase + Vercel) para uso no celular.
2. Aqui: login com argon2, sessões com expiração, editar itens nas abas.
3. Deploy no Render + Supabase e, se quiser, domínio `.dev`.
