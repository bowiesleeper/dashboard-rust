//! Dashboard do Marcio — esqueleto em Rust (Axum + sqlx + Postgres).
//!
//! Dois modos de rodar:
//! - Sem `DATABASE_URL`: modo memória, com dados de exemplo genéricos.
//!   Serve para ver rodando na hora, sem configurar nada. Os dados somem
//!   quando o programa fecha.
//! - Com `DATABASE_URL` (ex.: Postgres do Supabase): usa sqlx de verdade
//!   e cria as tabelas se ainda não existirem.
//!
//! Login: se `DASHBOARD_PASSWORD` estiver definida, as rotas `/api/*`
//! exigem sessão (cookie HttpOnly) obtida em `POST /login`. Sem a
//! variável, o app abre direto — pensado só para teste local.

use std::collections::{HashMap, HashSet};
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::{Duration, Instant};

use axum::{
    extract::{ConnectInfo, Path, Request, State},
    http::{header, HeaderMap, StatusCode},
    middleware::{self, Next},
    response::{Html, IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use tokio::sync::Mutex;
use uuid::Uuid;

mod pagina;

// ---------------------------------------------------------------- modelos

#[derive(Clone, Serialize, Deserialize)]
struct Tarefa {
    id: Uuid,
    titulo: String,
    prazo: Option<String>,
    feita: bool,
}

#[derive(Clone, Serialize, Deserialize)]
struct Estudo {
    id: Uuid,
    tema: String,
    minutos: i32,
    data: Option<String>,
}

#[derive(Clone, Serialize, Deserialize)]
struct Vaga {
    id: Uuid,
    empresa: String,
    cargo: String,
    status: String,
    prazo: Option<String>,
}

#[derive(Clone, Serialize, Deserialize)]
struct Financa {
    id: Uuid,
    descricao: String,
    tipo: String,
    valor: f64,
    vencimento: Option<String>,
}

#[derive(Clone, Serialize, Deserialize)]
struct Divida {
    id: Uuid,
    nome: String,
    tipo: String,
    parcela: f64,
    parcelas_restantes: i32,
    juros_mensal: Option<f64>,
    vencimento: Option<String>,
}

// ------------------------------------------------------- entradas (JSON)

#[derive(Deserialize)]
struct NovaTarefa {
    titulo: String,
    prazo: Option<String>,
}

#[derive(Deserialize)]
struct AtualizaTarefa {
    titulo: Option<String>,
    prazo: Option<String>,
    feita: Option<bool>,
}

#[derive(Deserialize)]
struct NovoEstudo {
    tema: String,
    minutos: i32,
    data: Option<String>,
}

#[derive(Deserialize)]
struct NovaVaga {
    empresa: String,
    cargo: String,
    status: Option<String>,
    prazo: Option<String>,
}

#[derive(Deserialize)]
struct AtualizaVaga {
    status: Option<String>,
}

#[derive(Deserialize)]
struct NovaFinanca {
    descricao: String,
    tipo: String,
    valor: f64,
    vencimento: Option<String>,
}

fn tipo_consignado() -> String {
    "consignado".into()
}

#[derive(Deserialize)]
struct NovaDivida {
    nome: String,
    #[serde(default = "tipo_consignado")]
    tipo: String,
    parcela: f64,
    parcelas_restantes: i32,
    juros_mensal: Option<f64>,
    vencimento: Option<String>,
}

#[derive(Deserialize)]
struct AtualizaDivida {
    nome: Option<String>,
    tipo: Option<String>,
    parcela: Option<f64>,
    parcelas_restantes: Option<i32>,
    juros_mensal: Option<f64>,
    vencimento: Option<String>,
}

#[derive(Deserialize, Serialize)]
struct Configuracao {
    #[serde(default)]
    renda_mensal: Option<f64>,
    #[serde(default)]
    youtube_url: Option<String>,
    // Painel "Salário e produção" (editável na tela, salvo no banco).
    #[serde(default)]
    salario_base: Option<f64>,
    #[serde(default)]
    producao: Option<f64>,
    #[serde(default)]
    inss: Option<f64>,
    #[serde(default)]
    pat: Option<f64>,
    #[serde(default)]
    vale_alimentacao: Option<f64>,
}

#[derive(Deserialize)]
struct Login {
    senha: String,
}

// ------------------------------------------------------------------ banco

#[derive(Default)]
struct Memoria {
    tarefas: Vec<Tarefa>,
    estudos: Vec<Estudo>,
    vagas: Vec<Vaga>,
    financas: Vec<Financa>,
    dividas: Vec<Divida>,
    renda_mensal: f64,
    youtube_url: String,
    salario_base: f64,
    producao: f64,
    inss: f64,
    pat: f64,
    vale_alimentacao: f64,
    seed_dividas_hash: String,
    seed_config_hash: String,
}

enum Banco {
    Memoria(Mutex<Memoria>),
    Postgres(PgPool),
}

struct TentativasLogin {
    falhas: u32,
    bloqueado_ate: Option<Instant>,
}

struct Estado {
    banco: Banco,
    senha: Option<String>,
    sessoes: Mutex<HashSet<String>>,
    tentativas: Mutex<HashMap<String, TentativasLogin>>,
}

type Compartilhado = Arc<Estado>;

fn memoria_com_exemplos() -> Memoria {
    Memoria {
        tarefas: vec![Tarefa {
            id: Uuid::new_v4(),
            titulo: "Exemplo: revisar a sessão de estudos da semana".into(),
            prazo: None,
            feita: false,
        }],
        estudos: vec![Estudo {
            id: Uuid::new_v4(),
            tema: "Exemplo: fundamentos de redes".into(),
            minutos: 45,
            data: None,
        }],
        vagas: vec![Vaga {
            id: Uuid::new_v4(),
            empresa: "Empresa exemplo".into(),
            cargo: "Estágio em TI".into(),
            status: "A enviar".into(),
            prazo: None,
        }],
        financas: vec![Financa {
            id: Uuid::new_v4(),
            descricao: "Exemplo: conta do mês".into(),
            tipo: "despesa".into(),
            valor: 100.0,
            vencimento: None,
        }],
        dividas: vec![
            Divida {
                id: Uuid::new_v4(),
                nome: "Exemplo: consignado".into(),
                tipo: "consignado".into(),
                parcela: 250.0,
                parcelas_restantes: 12,
                juros_mensal: Some(1.5),
                vencimento: None,
            },
            Divida {
                id: Uuid::new_v4(),
                nome: "Exemplo: cartão".into(),
                tipo: "cartão".into(),
                parcela: 150.0,
                parcelas_restantes: 6,
                juros_mensal: Some(3.0),
                vencimento: None,
            },
        ],
        renda_mensal: 3000.0,
        youtube_url: String::new(),
        // Valores redondos de exemplo; os reais ele lança no painel
        // (ficam só no banco) ou semeia via SEED_CONFIG_JSON no Render.
        salario_base: 3000.0,
        producao: 100.0,
        inss: 250.0,
        pat: 25.0,
        vale_alimentacao: 600.0,
        seed_dividas_hash: String::new(),
        seed_config_hash: String::new(),
    }
}

const SCHEMA: &str = include_str!("../migrations/001_schema.sql");

// ------------------------------------------------------------- seed (env)
//
// Os valores reais (consignados, salário) NÃO ficam no código-fonte, que
// é público. Eles entram por variável de ambiente no Render, uma vez:
//   SEED_DIVIDAS_JSON='[{"nome":"...","tipo":"consignado","parcela":0,
//     "parcelas_restantes":0,"juros_mensal":0}]'
//   SEED_CONFIG_JSON='{"salario_base":0,"producao":0,"inss":0,"pat":0,
//     "vale_alimentacao":0,"renda_mensal":0}'
// Idempotente: o hash do JSON aplicado fica gravado; subir de novo com o
// mesmo JSON não duplica nada (e dívida apagada na tela não volta). Se o
// JSON mudar, só entram itens que ainda não existam iguais no banco.

fn hash_texto(texto: &str) -> String {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    let mut h = DefaultHasher::new();
    texto.hash(&mut h);
    format!("{:016x}", h.finish())
}

async fn marcador_seed(banco: &Banco, chave: &str) -> String {
    match banco {
        Banco::Memoria(m) => {
            let mem = m.lock().await;
            match chave {
                "seed_dividas_aplicado" => mem.seed_dividas_hash.clone(),
                _ => mem.seed_config_hash.clone(),
            }
        }
        Banco::Postgres(pool) => sqlx::query_as::<_, (String,)>(
            "select valor from configuracoes_texto where chave = $1",
        )
        .bind(chave)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
        .map(|(v,)| v)
        .unwrap_or_default(),
    }
}

async fn gravar_marcador_seed(banco: &Banco, chave: &str, hash: &str) {
    match banco {
        Banco::Memoria(m) => {
            let mut mem = m.lock().await;
            match chave {
                "seed_dividas_aplicado" => mem.seed_dividas_hash = hash.to_string(),
                _ => mem.seed_config_hash = hash.to_string(),
            }
        }
        Banco::Postgres(pool) => {
            let _ = sqlx::query(
                "insert into configuracoes_texto (chave, valor) values ($1, $2) \
                 on conflict (chave) do update set valor = excluded.valor",
            )
            .bind(chave)
            .bind(hash)
            .execute(pool)
            .await;
        }
    }
}

async fn aplicar_seed_dividas(banco: &Banco) {
    let Ok(bruto) = std::env::var("SEED_DIVIDAS_JSON") else { return };
    if bruto.trim().is_empty() {
        return;
    }
    let hash = hash_texto(&bruto);
    if marcador_seed(banco, "seed_dividas_aplicado").await == hash {
        return;
    }
    let itens: Vec<NovaDivida> = match serde_json::from_str(&bruto) {
        Ok(v) => v,
        Err(_) => {
            eprintln!("SEED_DIVIDAS_JSON inválido (esperado: lista JSON de dívidas); nada semeado.");
            return;
        }
    };
    let (mut inseridas, mut puladas) = (0u32, 0u32);
    for d in itens {
        if !divida_valida(&d.nome, &d.tipo, d.parcela, d.parcelas_restantes, d.juros_mensal) {
            puladas += 1;
            continue;
        }
        let divida = Divida {
            id: Uuid::new_v4(),
            nome: d.nome.trim().to_string(),
            tipo: d.tipo.trim().to_string(),
            parcela: d.parcela,
            parcelas_restantes: d.parcelas_restantes,
            juros_mensal: d.juros_mensal,
            vencimento: d.vencimento,
        };
        let entrou = match banco {
            Banco::Memoria(m) => {
                let mut mem = m.lock().await;
                let ja_existe = mem.dividas.iter().any(|x| {
                    x.nome == divida.nome
                        && x.tipo == divida.tipo
                        && (x.parcela - divida.parcela).abs() < 0.005
                        && x.parcelas_restantes == divida.parcelas_restantes
                        && x.juros_mensal == divida.juros_mensal
                });
                if ja_existe {
                    false
                } else {
                    mem.dividas.push(divida);
                    true
                }
            }
            Banco::Postgres(pool) => sqlx::query(
                "insert into dividas (id, nome, tipo, parcela, parcelas_restantes, juros_mensal, vencimento) \
                 select $1, $2, $3, $4, $5, $6, $7::date \
                 where not exists (select 1 from dividas where nome = $2 and tipo = $3 \
                   and parcela = $4 and parcelas_restantes = $5 \
                   and juros_mensal is not distinct from $6)",
            )
            .bind(divida.id)
            .bind(&divida.nome)
            .bind(&divida.tipo)
            .bind(divida.parcela)
            .bind(divida.parcelas_restantes)
            .bind(divida.juros_mensal)
            .bind(&divida.vencimento)
            .execute(pool)
            .await
            .map(|r| r.rows_affected() > 0)
            .unwrap_or(false),
        };
        if entrou {
            inseridas += 1;
        } else {
            puladas += 1;
        }
    }
    gravar_marcador_seed(banco, "seed_dividas_aplicado", &hash).await;
    println!("Seed de dívidas aplicado: {inseridas} inserida(s), {puladas} pulada(s) (já existiam ou inválidas).");
}

async fn aplicar_seed_config(banco: &Banco) {
    let Ok(bruto) = std::env::var("SEED_CONFIG_JSON") else { return };
    if bruto.trim().is_empty() {
        return;
    }
    let hash = hash_texto(&bruto);
    if marcador_seed(banco, "seed_config_aplicado").await == hash {
        return;
    }
    let cfg: Configuracao = match serde_json::from_str(&bruto) {
        Ok(v) => v,
        Err(_) => {
            eprintln!("SEED_CONFIG_JSON inválido (esperado: objeto JSON); nada semeado.");
            return;
        }
    };
    // Reaproveita a mesma gravação do painel, sem expor valores no log.
    let estado_tmp = Estado {
        banco: match banco {
            Banco::Memoria(_) => Banco::Memoria(Mutex::new(Memoria::default())),
            Banco::Postgres(pool) => Banco::Postgres(pool.clone()),
        },
        senha: None,
        sessoes: Mutex::new(HashSet::new()),
        tentativas: Mutex::new(HashMap::new()),
    };
    match banco {
        Banco::Memoria(m) => {
            let mut mem = m.lock().await;
            aplicar_config_memoria(&mut mem, &cfg);
        }
        Banco::Postgres(_) => {
            let _ = salvar_configuracao(State(Arc::new(estado_tmp)), Json(cfg)).await;
        }
    }
    gravar_marcador_seed(banco, "seed_config_aplicado", &hash).await;
    println!("Seed de configuração aplicado (salário/produção).");
}

async fn conectar_banco() -> Banco {
    let banco = match std::env::var("DATABASE_URL") {
        Ok(url) if !url.trim().is_empty() => {
            let pool = PgPool::connect(&url)
                .await
                .expect("não consegui conectar no Postgres da DATABASE_URL");
            sqlx::raw_sql(SCHEMA)
                .execute(&pool)
                .await
                .expect("não consegui criar as tabelas (migrations/001_schema.sql)");
            println!("Banco: Postgres via sqlx (DATABASE_URL definida).");
            Banco::Postgres(pool)
        }
        _ => {
            println!("Banco: modo memória com dados de exemplo (sem DATABASE_URL).");
            Banco::Memoria(Mutex::new(memoria_com_exemplos()))
        }
    };
    aplicar_seed_dividas(&banco).await;
    aplicar_seed_config(&banco).await;
    banco
}

// ------------------------------------------------------------------- erro

fn erro(status: StatusCode, msg: &str) -> Response {
    (status, Json(serde_json::json!({ "erro": msg }))).into_response()
}

fn erro_banco(e: sqlx::Error) -> Response {
    eprintln!("erro de banco: {e}");
    erro(StatusCode::INTERNAL_SERVER_ERROR, "erro no banco de dados")
}

// ------------------------------------------------------------------ login

fn token_aleatorio() -> String {
    // 32 bytes de /dev/urandom em hexadecimal; sem crate extra.
    let mut buf = [0u8; 32];
    let lido = std::fs::File::open("/dev/urandom")
        .and_then(|mut f| {
            use std::io::Read;
            f.read_exact(&mut buf)
        })
        .is_ok();
    if !lido {
        // Reserva improvável: mistura tempo e pid.
        let t = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        for (i, b) in buf.iter_mut().enumerate() {
            *b = ((t >> (i % 16 * 8)) & 0xff) as u8 ^ (std::process::id() as u8);
        }
    }
    buf.iter().map(|b| format!("{b:02x}")).collect()
}

fn cookie_sessao(req: &Request) -> Option<String> {
    let bruto = req.headers().get(header::COOKIE)?.to_str().ok()?;
    bruto.split(';').find_map(|parte| {
        parte
            .trim()
            .strip_prefix("sessao=")
            .map(|v| v.to_string())
    })
}

async fn exige_sessao(
    State(estado): State<Compartilhado>,
    req: Request,
    next: Next,
) -> Response {
    if estado.senha.is_none() {
        return next.run(req).await; // modo local aberto
    }
    let ok = match cookie_sessao(&req) {
        Some(token) => estado.sessoes.lock().await.contains(&token),
        None => false,
    };
    if ok {
        next.run(req).await
    } else {
        erro(StatusCode::UNAUTHORIZED, "faça login para continuar")
    }
}

fn senha_confere(informada: &str, esperada: &str) -> bool {
    // Comparação em tempo constante em relação ao tamanho da maior senha:
    // não vaza, pelo tempo de resposta, quantos caracteres acertaram.
    let a = informada.as_bytes();
    let b = esperada.as_bytes();
    let mut diferenca = (a.len() ^ b.len()) as u32;
    for i in 0..a.len().max(b.len()) {
        let x = a.get(i).copied().unwrap_or(0) as u32;
        let y = b.get(i).copied().unwrap_or(0) as u32;
        diferenca |= x ^ y;
    }
    diferenca == 0
}

fn chave_login(cabecalhos: &HeaderMap, endereco: SocketAddr) -> String {
    // Atrás do proxy do Render, o IP real vem no X-Forwarded-For.
    if let Some(valor) = cabecalhos.get("x-forwarded-for").and_then(|v| v.to_str().ok()) {
        if let Some(primeiro) = valor.split(',').next().map(str::trim).filter(|v| !v.is_empty()) {
            return primeiro.to_string();
        }
    }
    endereco.ip().to_string()
}

async fn login(
    State(estado): State<Compartilhado>,
    ConnectInfo(endereco): ConnectInfo<SocketAddr>,
    cabecalhos: HeaderMap,
    Json(dados): Json<Login>,
) -> Response {
    let Some(esperada) = &estado.senha else {
        return Json(serde_json::json!({ "ok": true, "modo": "local aberto" })).into_response();
    };
    let chave = chave_login(&cabecalhos, endereco);
    {
        let tentativas = estado.tentativas.lock().await;
        if let Some(t) = tentativas.get(&chave) {
            if let Some(ate) = t.bloqueado_ate {
                if ate > Instant::now() {
                    let segundos = (ate - Instant::now()).as_secs() + 1;
                    return erro(
                        StatusCode::TOO_MANY_REQUESTS,
                        &format!("muitas tentativas erradas; tente de novo em {segundos} segundos"),
                    );
                }
            }
        }
    }
    if senha_confere(&dados.senha, esperada) {
        estado.tentativas.lock().await.remove(&chave);
        let token = token_aleatorio();
        estado.sessoes.lock().await.insert(token.clone());
        return (
            [(
                header::SET_COOKIE,
                format!("sessao={token}; HttpOnly; Path=/; SameSite=Lax; Max-Age=604800"),
            )],
            Json(serde_json::json!({ "ok": true })),
        )
            .into_response();
    }
    let falhas = {
        let mut tentativas = estado.tentativas.lock().await;
        let t = tentativas
            .entry(chave.clone())
            .or_insert(TentativasLogin { falhas: 0, bloqueado_ate: None });
        if t.bloqueado_ate.map(|ate| ate <= Instant::now()).unwrap_or(false) {
            t.falhas = 0;
            t.bloqueado_ate = None;
        }
        t.falhas += 1;
        if t.falhas >= 5 {
            t.bloqueado_ate = Some(Instant::now() + Duration::from_secs(300));
        }
        t.falhas
    };
    // Atraso progressivo: 200ms, 400ms, 800ms, 1,6s, 3,2s...
    let atraso = Duration::from_millis(200u64 << (falhas - 1).min(4));
    tokio::time::sleep(atraso).await;
    if falhas >= 5 {
        erro(
            StatusCode::TOO_MANY_REQUESTS,
            "muitas tentativas erradas; login bloqueado por 5 minutos",
        )
    } else {
        erro(StatusCode::UNAUTHORIZED, "senha incorreta")
    }
}

async fn logout(State(estado): State<Compartilhado>, req: Request) -> Response {
    if let Some(token) = cookie_sessao(&req) {
        estado.sessoes.lock().await.remove(&token);
    }
    (
        [(
            header::SET_COOKIE,
            "sessao=; HttpOnly; Path=/; SameSite=Lax; Max-Age=0".to_string(),
        )],
        Json(serde_json::json!({ "ok": true })),
    )
        .into_response()
}

async fn sessao(State(estado): State<Compartilhado>, req: Request) -> Response {
    let logado = estado.senha.is_none()
        || cookie_sessao(&req)
            .map(|t| estado.sessoes.try_lock().map(|s| s.contains(&t)).unwrap_or(false))
            .unwrap_or(false);
    Json(serde_json::json!({
        "logado": logado,
        "login_exigido": estado.senha.is_some(),
        "banco": match estado.banco { Banco::Memoria(_) => "memória (exemplos)", Banco::Postgres(_) => "postgres" },
    }))
    .into_response()
}

// ----------------------------------------------------------------- página

async fn pagina() -> Html<&'static str> {
    Html(pagina::PAGINA)
}

async fn health() -> Json<serde_json::Value> {
    Json(serde_json::json!({ "status": "ok", "versao": env!("CARGO_PKG_VERSION") }))
}

// ------------------------------------------------------------- CRUD: tarefas

async fn listar_tarefas(State(estado): State<Compartilhado>) -> Response {
    match &estado.banco {
        Banco::Memoria(m) => Json(m.lock().await.tarefas.clone()).into_response(),
        Banco::Postgres(pool) => {
            let linhas = sqlx::query_as::<_, (Uuid, String, Option<String>, bool)>(
                "select id, titulo, prazo::text, feita from tarefas order by created_at",
            )
            .fetch_all(pool)
            .await;
            match linhas {
                Ok(l) => Json(
                    l.into_iter()
                        .map(|(id, titulo, prazo, feita)| Tarefa { id, titulo, prazo, feita })
                        .collect::<Vec<_>>(),
                )
                .into_response(),
                Err(e) => erro_banco(e),
            }
        }
    }
}

async fn criar_tarefa(State(estado): State<Compartilhado>, Json(d): Json<NovaTarefa>) -> Response {
    if d.titulo.trim().is_empty() {
        return erro(StatusCode::BAD_REQUEST, "título é obrigatório");
    }
    let tarefa = Tarefa {
        id: Uuid::new_v4(),
        titulo: d.titulo,
        prazo: d.prazo,
        feita: false,
    };
    match &estado.banco {
        Banco::Memoria(m) => {
            m.lock().await.tarefas.push(tarefa.clone());
            (StatusCode::CREATED, Json(tarefa)).into_response()
        }
        Banco::Postgres(pool) => {
            let r = sqlx::query(
                "insert into tarefas (id, titulo, prazo, feita) values ($1, $2, $3::date, $4)",
            )
            .bind(tarefa.id)
            .bind(&tarefa.titulo)
            .bind(&tarefa.prazo)
            .bind(tarefa.feita)
            .execute(pool)
            .await;
            match r {
                Ok(_) => (StatusCode::CREATED, Json(tarefa)).into_response(),
                Err(e) => erro_banco(e),
            }
        }
    }
}

async fn atualizar_tarefa(
    State(estado): State<Compartilhado>,
    Path(id): Path<Uuid>,
    Json(d): Json<AtualizaTarefa>,
) -> Response {
    match &estado.banco {
        Banco::Memoria(m) => {
            let mut mem = m.lock().await;
            match mem.tarefas.iter_mut().find(|t| t.id == id) {
                Some(t) => {
                    if let Some(v) = d.titulo { t.titulo = v; }
                    if d.prazo.is_some() { t.prazo = d.prazo; }
                    if let Some(v) = d.feita { t.feita = v; }
                    Json(t.clone()).into_response()
                }
                None => erro(StatusCode::NOT_FOUND, "tarefa não encontrada"),
            }
        }
        Banco::Postgres(pool) => {
            let r = sqlx::query(
                "update tarefas set titulo = coalesce($2, titulo), \
                 prazo = coalesce($3::date, prazo), feita = coalesce($4, feita) where id = $1",
            )
            .bind(id)
            .bind(&d.titulo)
            .bind(&d.prazo)
            .bind(d.feita)
            .execute(pool)
            .await;
            match r {
                Ok(res) if res.rows_affected() > 0 => {
                    Json(serde_json::json!({ "ok": true })).into_response()
                }
                Ok(_) => erro(StatusCode::NOT_FOUND, "tarefa não encontrada"),
                Err(e) => erro_banco(e),
            }
        }
    }
}

async fn apagar_tarefa(State(estado): State<Compartilhado>, Path(id): Path<Uuid>) -> Response {
    apagar(&estado, "tarefas", id).await
}

// ------------------------------------------------------------- CRUD: estudos

async fn listar_estudos(State(estado): State<Compartilhado>) -> Response {
    match &estado.banco {
        Banco::Memoria(m) => Json(m.lock().await.estudos.clone()).into_response(),
        Banco::Postgres(pool) => {
            let linhas = sqlx::query_as::<_, (Uuid, String, i32, Option<String>)>(
                "select id, tema, minutos, data::text from estudos order by created_at",
            )
            .fetch_all(pool)
            .await;
            match linhas {
                Ok(l) => Json(
                    l.into_iter()
                        .map(|(id, tema, minutos, data)| Estudo { id, tema, minutos, data })
                        .collect::<Vec<_>>(),
                )
                .into_response(),
                Err(e) => erro_banco(e),
            }
        }
    }
}

async fn criar_estudo(State(estado): State<Compartilhado>, Json(d): Json<NovoEstudo>) -> Response {
    if d.tema.trim().is_empty() || d.minutos <= 0 {
        return erro(StatusCode::BAD_REQUEST, "tema e minutos (> 0) são obrigatórios");
    }
    let estudo = Estudo { id: Uuid::new_v4(), tema: d.tema, minutos: d.minutos, data: d.data };
    match &estado.banco {
        Banco::Memoria(m) => {
            m.lock().await.estudos.push(estudo.clone());
            (StatusCode::CREATED, Json(estudo)).into_response()
        }
        Banco::Postgres(pool) => {
            let r = sqlx::query(
                "insert into estudos (id, tema, minutos, data) values ($1, $2, $3, $4::date)",
            )
            .bind(estudo.id)
            .bind(&estudo.tema)
            .bind(estudo.minutos)
            .bind(&estudo.data)
            .execute(pool)
            .await;
            match r {
                Ok(_) => (StatusCode::CREATED, Json(estudo)).into_response(),
                Err(e) => erro_banco(e),
            }
        }
    }
}

async fn apagar_estudo(State(estado): State<Compartilhado>, Path(id): Path<Uuid>) -> Response {
    apagar(&estado, "estudos", id).await
}

// ---------------------------------------------------------------- CRUD: vagas

async fn listar_vagas(State(estado): State<Compartilhado>) -> Response {
    match &estado.banco {
        Banco::Memoria(m) => Json(m.lock().await.vagas.clone()).into_response(),
        Banco::Postgres(pool) => {
            let linhas = sqlx::query_as::<_, (Uuid, String, String, String, Option<String>)>(
                "select id, empresa, cargo, status, prazo::text from vagas order by created_at",
            )
            .fetch_all(pool)
            .await;
            match linhas {
                Ok(l) => Json(
                    l.into_iter()
                        .map(|(id, empresa, cargo, status, prazo)| Vaga {
                            id, empresa, cargo, status, prazo,
                        })
                        .collect::<Vec<_>>(),
                )
                .into_response(),
                Err(e) => erro_banco(e),
            }
        }
    }
}

async fn criar_vaga(State(estado): State<Compartilhado>, Json(d): Json<NovaVaga>) -> Response {
    if d.empresa.trim().is_empty() || d.cargo.trim().is_empty() {
        return erro(StatusCode::BAD_REQUEST, "empresa e cargo são obrigatórios");
    }
    let vaga = Vaga {
        id: Uuid::new_v4(),
        empresa: d.empresa,
        cargo: d.cargo,
        status: d.status.unwrap_or_else(|| "A enviar".into()),
        prazo: d.prazo,
    };
    match &estado.banco {
        Banco::Memoria(m) => {
            m.lock().await.vagas.push(vaga.clone());
            (StatusCode::CREATED, Json(vaga)).into_response()
        }
        Banco::Postgres(pool) => {
            let r = sqlx::query(
                "insert into vagas (id, empresa, cargo, status, prazo) \
                 values ($1, $2, $3, $4, $5::date)",
            )
            .bind(vaga.id)
            .bind(&vaga.empresa)
            .bind(&vaga.cargo)
            .bind(&vaga.status)
            .bind(&vaga.prazo)
            .execute(pool)
            .await;
            match r {
                Ok(_) => (StatusCode::CREATED, Json(vaga)).into_response(),
                Err(e) => erro_banco(e),
            }
        }
    }
}

async fn atualizar_vaga(
    State(estado): State<Compartilhado>,
    Path(id): Path<Uuid>,
    Json(d): Json<AtualizaVaga>,
) -> Response {
    match &estado.banco {
        Banco::Memoria(m) => {
            let mut mem = m.lock().await;
            match mem.vagas.iter_mut().find(|v| v.id == id) {
                Some(v) => {
                    if let Some(s) = d.status { v.status = s; }
                    Json(v.clone()).into_response()
                }
                None => erro(StatusCode::NOT_FOUND, "vaga não encontrada"),
            }
        }
        Banco::Postgres(pool) => {
            let r = sqlx::query("update vagas set status = coalesce($2, status) where id = $1")
                .bind(id)
                .bind(&d.status)
                .execute(pool)
                .await;
            match r {
                Ok(res) if res.rows_affected() > 0 => {
                    Json(serde_json::json!({ "ok": true })).into_response()
                }
                Ok(_) => erro(StatusCode::NOT_FOUND, "vaga não encontrada"),
                Err(e) => erro_banco(e),
            }
        }
    }
}

async fn apagar_vaga(State(estado): State<Compartilhado>, Path(id): Path<Uuid>) -> Response {
    apagar(&estado, "vagas", id).await
}

// ------------------------------------------------------------ CRUD: finanças

async fn listar_financas(State(estado): State<Compartilhado>) -> Response {
    match &estado.banco {
        Banco::Memoria(m) => Json(m.lock().await.financas.clone()).into_response(),
        Banco::Postgres(pool) => {
            let linhas = sqlx::query_as::<_, (Uuid, String, String, f64, Option<String>)>(
                "select id, descricao, tipo, valor::float8, vencimento::text \
                 from financas order by created_at",
            )
            .fetch_all(pool)
            .await;
            match linhas {
                Ok(l) => Json(
                    l.into_iter()
                        .map(|(id, descricao, tipo, valor, vencimento)| Financa {
                            id, descricao, tipo, valor, vencimento,
                        })
                        .collect::<Vec<_>>(),
                )
                .into_response(),
                Err(e) => erro_banco(e),
            }
        }
    }
}

async fn criar_financa(State(estado): State<Compartilhado>, Json(d): Json<NovaFinanca>) -> Response {
    if d.descricao.trim().is_empty() || !["receita", "despesa"].contains(&d.tipo.as_str()) || d.valor < 0.0 {
        return erro(
            StatusCode::BAD_REQUEST,
            "descrição, tipo (receita/despesa) e valor (>= 0) são obrigatórios",
        );
    }
    let financa = Financa {
        id: Uuid::new_v4(),
        descricao: d.descricao,
        tipo: d.tipo,
        valor: d.valor,
        vencimento: d.vencimento,
    };
    match &estado.banco {
        Banco::Memoria(m) => {
            m.lock().await.financas.push(financa.clone());
            (StatusCode::CREATED, Json(financa)).into_response()
        }
        Banco::Postgres(pool) => {
            let r = sqlx::query(
                "insert into financas (id, descricao, tipo, valor, vencimento) \
                 values ($1, $2, $3, $4, $5::date)",
            )
            .bind(financa.id)
            .bind(&financa.descricao)
            .bind(&financa.tipo)
            .bind(financa.valor)
            .bind(&financa.vencimento)
            .execute(pool)
            .await;
            match r {
                Ok(_) => (StatusCode::CREATED, Json(financa)).into_response(),
                Err(e) => erro_banco(e),
            }
        }
    }
}

async fn apagar_financa(State(estado): State<Compartilhado>, Path(id): Path<Uuid>) -> Response {
    apagar(&estado, "financas", id).await
}

// ------------------------------------------------------------- CRUD: dívidas

fn divida_valida(nome: &str, tipo: &str, parcela: f64, restantes: i32, juros: Option<f64>) -> bool {
    !nome.trim().is_empty()
        && !tipo.trim().is_empty()
        && parcela > 0.0
        && (1..=600).contains(&restantes)
        && juros.map(|j| (0.0..=100.0).contains(&j)).unwrap_or(true)
}

async fn listar_dividas(State(estado): State<Compartilhado>) -> Response {
    match &estado.banco {
        Banco::Memoria(m) => Json(m.lock().await.dividas.clone()).into_response(),
        Banco::Postgres(pool) => {
            let linhas = sqlx::query_as::<_, (Uuid, String, String, f64, i32, Option<f64>, Option<String>)>(
                "select id, nome, tipo, parcela::float8, parcelas_restantes, \
                 juros_mensal::float8, vencimento::text from dividas order by criado_em",
            )
            .fetch_all(pool)
            .await;
            match linhas {
                Ok(l) => Json(
                    l.into_iter()
                        .map(|(id, nome, tipo, parcela, parcelas_restantes, juros_mensal, vencimento)| Divida {
                            id, nome, tipo, parcela, parcelas_restantes, juros_mensal, vencimento,
                        })
                        .collect::<Vec<_>>(),
                )
                .into_response(),
                Err(e) => erro_banco(e),
            }
        }
    }
}

async fn criar_divida(State(estado): State<Compartilhado>, Json(d): Json<NovaDivida>) -> Response {
    if !divida_valida(&d.nome, &d.tipo, d.parcela, d.parcelas_restantes, d.juros_mensal) {
        return erro(
            StatusCode::BAD_REQUEST,
            "nome, tipo, parcela (> 0) e parcelas restantes (1 a 600) são obrigatórios; juros entre 0 e 100",
        );
    }
    let divida = Divida {
        id: Uuid::new_v4(),
        nome: d.nome,
        tipo: d.tipo,
        parcela: d.parcela,
        parcelas_restantes: d.parcelas_restantes,
        juros_mensal: d.juros_mensal,
        vencimento: d.vencimento,
    };
    match &estado.banco {
        Banco::Memoria(m) => {
            m.lock().await.dividas.push(divida.clone());
            (StatusCode::CREATED, Json(divida)).into_response()
        }
        Banco::Postgres(pool) => {
            let r = sqlx::query(
                "insert into dividas (id, nome, tipo, parcela, parcelas_restantes, juros_mensal, vencimento) \
                 values ($1, $2, $3, $4, $5, $6, $7::date)",
            )
            .bind(divida.id)
            .bind(&divida.nome)
            .bind(&divida.tipo)
            .bind(divida.parcela)
            .bind(divida.parcelas_restantes)
            .bind(divida.juros_mensal)
            .bind(&divida.vencimento)
            .execute(pool)
            .await;
            match r {
                Ok(_) => (StatusCode::CREATED, Json(divida)).into_response(),
                Err(e) => erro_banco(e),
            }
        }
    }
}

async fn atualizar_divida(
    State(estado): State<Compartilhado>,
    Path(id): Path<Uuid>,
    Json(d): Json<AtualizaDivida>,
) -> Response {
    match &estado.banco {
        Banco::Memoria(m) => {
            let mut mem = m.lock().await;
            match mem.dividas.iter_mut().find(|x| x.id == id) {
                Some(x) => {
                    let nova = Divida {
                        id: x.id,
                        nome: d.nome.unwrap_or_else(|| x.nome.clone()),
                        tipo: d.tipo.unwrap_or_else(|| x.tipo.clone()),
                        parcela: d.parcela.unwrap_or(x.parcela),
                        parcelas_restantes: d.parcelas_restantes.unwrap_or(x.parcelas_restantes),
                        juros_mensal: d.juros_mensal.or(x.juros_mensal),
                        vencimento: d.vencimento.or_else(|| x.vencimento.clone()),
                    };
                    if !divida_valida(&nova.nome, &nova.tipo, nova.parcela, nova.parcelas_restantes, nova.juros_mensal) {
                        return erro(StatusCode::BAD_REQUEST, "valores inválidos para a dívida");
                    }
                    *x = nova;
                    Json(x.clone()).into_response()
                }
                None => erro(StatusCode::NOT_FOUND, "dívida não encontrada"),
            }
        }
        Banco::Postgres(pool) => {
            let r = sqlx::query(
                "update dividas set nome = coalesce($2, nome), tipo = coalesce($3, tipo), \
                 parcela = coalesce($4, parcela), \
                 parcelas_restantes = coalesce($5, parcelas_restantes), \
                 juros_mensal = coalesce($6, juros_mensal), \
                 vencimento = coalesce($7::date, vencimento) where id = $1",
            )
            .bind(id)
            .bind(&d.nome)
            .bind(&d.tipo)
            .bind(d.parcela)
            .bind(d.parcelas_restantes)
            .bind(d.juros_mensal)
            .bind(&d.vencimento)
            .execute(pool)
            .await;
            match r {
                Ok(res) if res.rows_affected() > 0 => {
                    Json(serde_json::json!({ "ok": true })).into_response()
                }
                Ok(_) => erro(StatusCode::NOT_FOUND, "dívida não encontrada"),
                Err(e) => erro_banco(e),
            }
        }
    }
}

async fn apagar_divida(State(estado): State<Compartilhado>, Path(id): Path<Uuid>) -> Response {
    apagar(&estado, "dividas", id).await
}

fn valores_numericos(d: &Configuracao) -> Vec<(&'static str, f64)> {
    [
        ("renda_mensal", d.renda_mensal),
        ("salario_base", d.salario_base),
        ("producao", d.producao),
        ("inss", d.inss),
        ("pat", d.pat),
        ("vale_alimentacao", d.vale_alimentacao),
    ]
    .into_iter()
    .filter_map(|(chave, valor)| valor.map(|v| (chave, v)))
    .collect()
}

fn aplicar_config_memoria(mem: &mut Memoria, d: &Configuracao) {
    for (chave, valor) in valores_numericos(d) {
        if valor < 0.0 {
            continue;
        }
        match chave {
            "renda_mensal" => mem.renda_mensal = valor,
            "salario_base" => mem.salario_base = valor,
            "producao" => mem.producao = valor,
            "inss" => mem.inss = valor,
            "pat" => mem.pat = valor,
            "vale_alimentacao" => mem.vale_alimentacao = valor,
            _ => {}
        }
    }
    if let Some(y) = &d.youtube_url {
        mem.youtube_url = y.trim().to_string();
    }
}

fn configuracao_da_memoria(mem: &Memoria) -> Configuracao {
    Configuracao {
        renda_mensal: Some(mem.renda_mensal),
        youtube_url: Some(mem.youtube_url.clone()),
        salario_base: Some(mem.salario_base),
        producao: Some(mem.producao),
        inss: Some(mem.inss),
        pat: Some(mem.pat),
        vale_alimentacao: Some(mem.vale_alimentacao),
    }
}

async fn obter_configuracao(State(estado): State<Compartilhado>) -> Response {
    match &estado.banco {
        Banco::Memoria(m) => {
            let mem = m.lock().await;
            Json(configuracao_da_memoria(&mem)).into_response()
        }
        Banco::Postgres(pool) => {
            let numericos = sqlx::query_as::<_, (String, f64)>(
                "select chave, valor::float8 from configuracoes",
            )
            .fetch_all(pool)
            .await;
            let youtube = sqlx::query_as::<_, (String,)>(
                "select valor from configuracoes_texto where chave = 'youtube_url'",
            )
            .fetch_optional(pool)
            .await;
            match (numericos, youtube) {
                (Ok(linhas), Ok(y)) => {
                    let pegar = |chave: &str| {
                        linhas
                            .iter()
                            .find(|(c, _)| c == chave)
                            .map(|(_, v)| *v)
                            .unwrap_or(0.0)
                    };
                    Json(Configuracao {
                        renda_mensal: Some(pegar("renda_mensal")),
                        youtube_url: Some(y.map(|(v,)| v).unwrap_or_default()),
                        salario_base: Some(pegar("salario_base")),
                        producao: Some(pegar("producao")),
                        inss: Some(pegar("inss")),
                        pat: Some(pegar("pat")),
                        vale_alimentacao: Some(pegar("vale_alimentacao")),
                    })
                    .into_response()
                }
                (Err(e), _) | (_, Err(e)) => erro_banco(e),
            }
        }
    }
}

async fn salvar_configuracao(
    State(estado): State<Compartilhado>,
    Json(d): Json<Configuracao>,
) -> Response {
    if valores_numericos(&d).iter().any(|(_, v)| *v < 0.0) {
        return erro(StatusCode::BAD_REQUEST, "valores não podem ser negativos");
    }
    match &estado.banco {
        Banco::Memoria(m) => {
            let mut mem = m.lock().await;
            aplicar_config_memoria(&mut mem, &d);
            Json(configuracao_da_memoria(&mem)).into_response()
        }
        Banco::Postgres(pool) => {
            for (chave, valor) in valores_numericos(&d) {
                let res = sqlx::query(
                    "insert into configuracoes (chave, valor) values ($1, $2) \
                     on conflict (chave) do update set valor = excluded.valor",
                )
                .bind(chave)
                .bind(valor)
                .execute(pool)
                .await;
                if let Err(e) = res {
                    return erro_banco(e);
                }
            }
            if let Some(y) = &d.youtube_url {
                let res = sqlx::query(
                    "insert into configuracoes_texto (chave, valor) values ('youtube_url', $1) \
                     on conflict (chave) do update set valor = excluded.valor",
                )
                .bind(y.trim())
                .execute(pool)
                .await;
                if let Err(e) = res {
                    return erro_banco(e);
                }
            }
            obter_configuracao(State(estado)).await
        }
    }
}

// --------------------------------------------------------------- apagar geral

async fn apagar(estado: &Compartilhado, tabela: &str, id: Uuid) -> Response {
    match &estado.banco {
        Banco::Memoria(m) => {
            let mut mem = m.lock().await;
            let antes = match tabela {
                "tarefas" => { let n = mem.tarefas.len(); mem.tarefas.retain(|x| x.id != id); n }
                "estudos" => { let n = mem.estudos.len(); mem.estudos.retain(|x| x.id != id); n }
                "vagas" => { let n = mem.vagas.len(); mem.vagas.retain(|x| x.id != id); n }
                "dividas" => { let n = mem.dividas.len(); mem.dividas.retain(|x| x.id != id); n }
                _ => { let n = mem.financas.len(); mem.financas.retain(|x| x.id != id); n }
            };
            let depois = match tabela {
                "tarefas" => mem.tarefas.len(),
                "estudos" => mem.estudos.len(),
                "vagas" => mem.vagas.len(),
                "dividas" => mem.dividas.len(),
                _ => mem.financas.len(),
            };
            if depois < antes {
                Json(serde_json::json!({ "ok": true })).into_response()
            } else {
                erro(StatusCode::NOT_FOUND, "registro não encontrado")
            }
        }
        Banco::Postgres(pool) => {
            // `tabela` vem só das rotas internas acima, nunca do usuário.
            let sql = format!("delete from {tabela} where id = $1");
            match sqlx::query(&sql).bind(id).execute(pool).await {
                Ok(res) if res.rows_affected() > 0 => {
                    Json(serde_json::json!({ "ok": true })).into_response()
                }
                Ok(_) => erro(StatusCode::NOT_FOUND, "registro não encontrado"),
                Err(e) => erro_banco(e),
            }
        }
    }
}

// --------------------------------------------------------------------- main

#[tokio::main]
async fn main() {
    let banco = conectar_banco().await;
    let senha = std::env::var("DASHBOARD_PASSWORD").ok().filter(|s| !s.is_empty());
    if senha.is_some() {
        println!("Login: exigido (DASHBOARD_PASSWORD definida).");
    } else {
        println!("Login: aberto, só para teste local (defina DASHBOARD_PASSWORD para exigir senha).");
    }

    let estado: Compartilhado = Arc::new(Estado {
        banco,
        senha,
        sessoes: Mutex::new(HashSet::new()),
        tentativas: Mutex::new(HashMap::new()),
    });

    let api = Router::new()
        .route("/tarefas", get(listar_tarefas).post(criar_tarefa))
        .route(
            "/tarefas/{id}",
            axum::routing::patch(atualizar_tarefa).delete(apagar_tarefa),
        )
        .route("/estudos", get(listar_estudos).post(criar_estudo))
        .route("/estudos/{id}", axum::routing::delete(apagar_estudo))
        .route("/vagas", get(listar_vagas).post(criar_vaga))
        .route(
            "/vagas/{id}",
            axum::routing::patch(atualizar_vaga).delete(apagar_vaga),
        )
        .route("/financas", get(listar_financas).post(criar_financa))
        .route("/financas/{id}", axum::routing::delete(apagar_financa))
        .route("/dividas", get(listar_dividas).post(criar_divida))
        .route(
            "/dividas/{id}",
            axum::routing::patch(atualizar_divida).delete(apagar_divida),
        )
        .route(
            "/configuracao",
            get(obter_configuracao).put(salvar_configuracao),
        )
        .route_layer(middleware::from_fn_with_state(estado.clone(), exige_sessao));

    let app = Router::new()
        .route("/", get(pagina))
        .route("/health", get(health))
        .route("/login", post(login))
        .route("/logout", post(logout))
        .route("/api/sessao", get(sessao))
        .nest("/api", api)
        .with_state(estado);

    let porta: u16 = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(3000);
    let endereco = format!("0.0.0.0:{porta}");
    let listener = tokio::net::TcpListener::bind(&endereco)
        .await
        .expect("não consegui abrir a porta");
    println!("Dashboard do Marcio (Rust) em http://localhost:{porta}");
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await
    .expect("servidor caiu");
}
