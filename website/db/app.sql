-- Everything the app can send us: anonymous usage numbers, if somebody said yes, and feedback they wrote.
-- https://www.whisprtypr.app/privacy-policy. The website can add to it and delete from it. Only the
-- maintainers can read it.

create schema if not exists app;

create table app.days (
  install uuid not null,
  day date not null default (now() at time zone 'utc')::date,
  version text not null,
  os text not null,
  plan text not null,
  used boolean not null,
  activated boolean not null,
  model text not null,
  features text[] not null,
  primary key (install, day)
);
create index on app.days (day);

create table app.feedback (
  id bigint generated always as identity primary key,
  sent_at timestamptz not null default now(),
  kind text not null,
  rating smallint check (rating between 1 and 5),
  message text not null,
  email text,
  version text not null,
  os text not null,
  answered boolean not null default false
);

alter table app.days enable row level security;
alter table app.feedback enable row level security;

create function public.app_ping(ping jsonb) returns void
language plpgsql security definer set search_path = '' as $$
begin
  if (select count(*) from app.days where day = (now() at time zone 'utc')::date) > 50000 then
    raise exception 'too many today';
  end if;
  insert into app.days (install, version, os, plan, used, activated, model, features)
  values (
    (ping->>'id')::uuid, left(ping->>'version', 20), left(ping->>'os', 20), left(ping->>'plan', 10),
    (ping->>'used')::boolean, (ping->>'activated')::boolean, left(ping->>'model', 60),
    array(select left(f, 30) from jsonb_array_elements_text(ping->'features') f limit 20)
  )
  on conflict (install, day) do update set
    version = excluded.version, plan = excluded.plan, model = excluded.model, features = excluded.features,
    used = app.days.used or excluded.used, activated = app.days.activated or excluded.activated;
end $$;

create function public.app_forget(install uuid) returns void
language sql security definer set search_path = '' as $$
  delete from app.days d where d.install = app_forget.install;
$$;

create function public.app_feedback(feedback jsonb) returns void
language plpgsql security definer set search_path = '' as $$
begin
  if (select count(*) from app.feedback where sent_at > now() - interval '1 day') > 500 then
    raise exception 'too many today';
  end if;
  insert into app.feedback (kind, rating, message, email, version, os)
  values (
    left(feedback->>'kind', 20), (feedback->>'rating')::smallint, left(feedback->>'message', 4000),
    left(feedback->>'email', 200), left(feedback->>'version', 20), left(feedback->>'os', 20)
  );
end $$;

revoke all on function public.app_ping(jsonb), public.app_forget(uuid), public.app_feedback(jsonb) from public;
do $$ begin
  grant execute on function public.app_ping(jsonb), public.app_forget(uuid), public.app_feedback(jsonb) to anon;
exception when undefined_object then null; end $$;

-- Numbers older than 13 months are deleted.
create extension if not exists pg_cron;
select cron.schedule('app-old-days', '17 3 * * *', $$delete from app.days where day < now() - interval '13 months'$$);

-- How many people use the app, one row per day.
create view app.overview with (security_invoker = true) as
select
  day,
  count(*) as running,
  count(*) filter (where used) as dictating,
  (select count(distinct w.install) from app.days w where w.used and w.day between d.day - 6 and d.day) as dictating_week,
  (select count(distinct m.install) from app.days m where m.used and m.day between d.day - 29 and d.day) as dictating_month,
  count(*) filter (where not exists (select 1 from app.days e where e.install = d.install and e.day < d.day)) as new_installs,
  count(*) filter (where plan = 'pro') as pro,
  count(*) filter (where plan = 'trial') as trial
from app.days d
group by day
order by day desc;

-- Of those first seen on a day: how many dictated 1 day and 7 to 13 days later.
create view app.retention with (security_invoker = true) as
with first as (select install, min(day) as day from app.days group by install)
select
  f.day as first_seen,
  count(*) as installs,
  count(*) filter (where exists (select 1 from app.days d where d.install = f.install and d.activated)) as activated,
  count(*) filter (where exists (select 1 from app.days d where d.install = f.install and d.used and d.day = f.day + 1)) as day_1,
  count(*) filter (where exists (select 1 from app.days d where d.install = f.install and d.used and d.day between f.day + 7 and f.day + 13)) as week_2
from first f
group by f.day
order by f.day desc;
