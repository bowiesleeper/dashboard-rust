-- Dashboard do Marcio (Rust) — schema Postgres
-- Equivalente ao schema do dashboard-web, sem user_id/RLS: aqui o login é
-- de usuário único (senha via DASHBOARD_PASSWORD) e quem acessa o banco é
-- só o programa em Rust, nunca o navegador direto.
-- O programa roda este arquivo sozinho ao subir com DATABASE_URL definida;
-- também dá para colar no SQL Editor do Supabase e clicar em Run.

create extension if not exists pgcrypto;

create table if not exists public.tarefas (
  id uuid primary key default gen_random_uuid(),
  titulo text not null,
  prazo date,
  feita boolean not null default false,
  created_at timestamptz not null default now()
);

create table if not exists public.estudos (
  id uuid primary key default gen_random_uuid(),
  tema text not null,
  minutos integer not null check (minutos > 0),
  data date,
  created_at timestamptz not null default now()
);

create table if not exists public.vagas (
  id uuid primary key default gen_random_uuid(),
  empresa text not null,
  cargo text not null,
  status text not null default 'A enviar',
  prazo date,
  created_at timestamptz not null default now()
);

create table if not exists public.financas (
  id uuid primary key default gen_random_uuid(),
  descricao text not null,
  tipo text not null check (tipo in ('receita', 'despesa')),
  valor numeric(12, 2) not null check (valor >= 0),
  vencimento date,
  created_at timestamptz not null default now()
);

-- v0.2.0 — Organizador de Dívidas e Consignados
create table if not exists public.dividas (
  id uuid primary key default gen_random_uuid(),
  nome text not null,
  tipo text not null,
  parcela numeric(12, 2) not null check (parcela > 0),
  parcelas_restantes integer not null check (parcelas_restantes between 1 and 600),
  juros_mensal numeric(6, 3) check (juros_mensal is null or juros_mensal between 0 and 100),
  vencimento date,
  criado_em timestamptz not null default now()
);

create table if not exists public.configuracoes (
  chave text primary key,
  valor numeric(12, 2) not null default 0
);

create table if not exists public.configuracoes_texto (
  chave text primary key,
  valor text not null default ''
);
