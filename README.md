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
| `SEED_DIVIDAS_JSON` | Opcional: lista JSON de dívidas/consignados semeada uma vez na subida (ver abaixo). |
| `SEED_CONFIG_JSON` | Opcional: objeto JSON de salário/produção/renda semeado uma vez na subida. |

### Semear valores reais sem expor no GitHub

O repositório é público, então valores reais (consignados, salário)
**não** vão no código. Eles entram só como variável de ambiente no
Render (Environment), por exemplo com valores fictícios:

```bash
SEED_DIVIDAS_JSON='[{"nome":"Consignado exemplo","tipo":"consignado","parcela":250.00,"parcelas_restantes":12,"juros_mensal":1.5}]'
SEED_CONFIG_JSON='{"salario_base":3000,"producao":100,"inss":250,"pat":25,"vale_alimentacao":600,"renda_mensal":2800}'
```

Na subida, o programa lê as variáveis e grava no banco. É
**idempotente**: o hash do JSON aplicado fica salvo
(`configuracoes_texto`), então reiniciar/redeployar com o mesmo JSON
não duplica nada nem ressuscita dívida apagada na tela. Se você
trocar o JSON, só entram itens que ainda não existam iguais
(nome, tipo, parcela, parcelas restantes e taxa). Depois de semear,
pode até apagar as variáveis do Render — os dados já estão no banco.
Alternativa sem variável: o botão **Importar consignados** na aba
Dívidas aceita colar linhas `nome;parcela;parcelas restantes;taxa`.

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

As tabelas (`tarefas`, `estudos`, `vagas`, `financas`, `dividas`,
`configuracoes`, `configuracoes_texto`) são criadas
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

- Usuário único; a senha continua vindo em texto puro da variável de
  ambiente `DASHBOARD_PASSWORD` (compatível com o que já está no
  Render), mas a comparação é em tempo constante. Hash argon2 fica
  para uma fase seguinte, sem mudar a configuração.
- Proteção contra força bruta no `/login` (v0.2.0): atraso progressivo
  a cada erro e bloqueio de 5 minutos após 5 tentativas erradas, por
  IP (usa o `X-Forwarded-For` atrás do proxy do Render). A trava fica
  em memória: reiniciar o servidor zera as tentativas.
- Sessões ficam na memória do programa: reiniciou o servidor, todo mundo
  precisa logar de novo. Sem expiração além do cookie de 7 dias.
- Mesmo com a trava, use uma senha longa e única.
- Sem `DASHBOARD_PASSWORD`, não há login nenhum. Nunca hospede assim.

## O que tem dentro (v0.2.1)

- **Hoje**: indicadores, player do YouTube (cole link/ID de vídeo ou
  playlist; fica salvo, sem autoplay), links rápidos só com ícones
  (Netflix, YouTube, Spotify, Discord, GitHub, LinkedIn, Cisco NetAcad,
  Gmail) e toques pessoais (Conan, Aurora — a gatinha laranja e gorda
  do Marcio —, filosofia, CCST).
- **Mini-player persistente** (v0.2.1): o player vive fora das seções
  das abas; ao trocar de aba ele encolhe para o canto inferior e o
  vídeo continua tocando sem reiniciar, com botões Expandir e Fechar.
  Ao voltar para Hoje, expande no mesmo ponto. Limite honesto: fechar
  a página ou a aba do navegador para o vídeo, como em qualquer site.
- **Dívidas**: Organizador de Dívidas e Consignados — renda mensal,
  parcelas/mês, % da renda comprometido, saldo devedor estimado, sobra,
  linha do tempo de término/liberação, ordens de ataque maior taxa ×
  menor saldo e simulação com extra mensal. Tudo salvo no banco.
  Importação de consignados por colagem (`nome;parcela;restantes;taxa`,
  sem duplicar iguais), referência da importação visível na tela e
  total restante a descontar. Painel **Salário e produção** editável
  (base, produção, INSS, PAT, vale) com líquido estimado sem/com
  produção e projeção do líquido ao fim de cada consignado.
- **Estudos, Vagas, Finanças, Tarefas, Novidades** (changelog no app).

## Rotas

| Rota | O que faz |
|---|---|
| `GET /` | Página do dashboard |
| `GET /health` | `{ "status": "ok", "versao": "0.2.1" }` |
| `POST /login` | `{ "senha": "..." }` → cookie de sessão |
| `POST /logout` | Encerra a sessão |
| `GET /api/sessao` | Se está logado, se login é exigido e qual banco |
| `GET/POST /api/tarefas` · `PATCH/DELETE /api/tarefas/{id}` | CRUD de tarefas |
| `GET/POST /api/estudos` · `DELETE /api/estudos/{id}` | CRUD de estudos |
| `GET/POST /api/vagas` · `PATCH/DELETE /api/vagas/{id}` | CRUD de vagas |
| `GET/POST /api/financas` · `DELETE /api/financas/{id}` | CRUD de finanças |
| `GET/POST /api/dividas` · `PATCH/DELETE /api/dividas/{id}` | CRUD de dívidas/consignados |
| `GET/PUT /api/configuracao` | Renda mensal, salário/produção/INSS/PAT/vale e link do player do YouTube |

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

1. Login com argon2 e sessões com expiração.
2. Editar itens direto nas abas (hoje: adicionar e excluir; dívidas
   também aceitam PATCH pela API).
3. Domínio `.dev` ligado no Render, se quiser.

## Deploy de uma versão nova

O código vive em `github.com/bowiesleeper/dashboard-rust` e o Render
faz deploy automático a cada push na `main`. Para publicar uma versão:
commit + push no GitHub e acompanhar o deploy no painel do Render.
As tabelas novas são criadas sozinhas na subida (schema idempotente),
e as variáveis `DATABASE_URL`/`DASHBOARD_PASSWORD` continuam as mesmas.
