-- V-03: which Thai characters split words in pg_trgm, and what that costs at 100k rows.
-- Text is random syllables, not personnel data. Everything is rolled back.
\pset pager off
\set ON_ERROR_STOP on
begin;
create extension if not exists pg_trgm with schema extensions;
set local search_path = public, extensions;
set local statement_timeout = '5min';
create schema v;

\echo '== characters that pg_trgm treats as word separators (a + char + b yields two words)'
select string_agg('U+' || upper(to_hex(cp)), ' ' order by cp) as separators
from generate_series(x'0E01'::int, x'0E5B'::int) cp
where cp not between x'0E3B'::int and x'0E3E'::int
  and show_trgm('aa' || chr(cp) || 'bb') = show_trgm('aa bb');

-- fold = drop the combining marks that split words: U+0E47..U+0E4C and U+0E4E (nikhahit U+0E4D does not split)
create function v.fold(t text) returns text language sql immutable parallel safe
as $$ select translate(t, U&'\0E47\0E48\0E49\0E4A\0E4B\0E4C\0E4E', '') $$;

select setseed(0.7) \g /dev/null
create table v.src as
with syl as (select array['สม','แก้ว','น้ำ','ทิพย์','ศักดิ์','วิ','ชัย','พร','รุ่ง','เรือง','กิ่ง','อ้อ','ใจ','ดี','จันทร์','เพ็ญ','บุญ','ส่ง','ต้น','กล้า','ฟ้า','ใส','มณี','รัตน์','ปาน','ทอง','คำ','แสง','ดาว','นภา'] a,
                    array['พยาบาลวิชาชีพ','นายแพทย์','เภสัชกร','เจ้าพนักงานธุรการ','นักเทคนิคการแพทย์','ผู้ช่วยพยาบาล'] p)
select i as id,
       a[1 + floor(random() * 30)::int] || a[1 + floor(random() * 30)::int] as first_name,
       a[1 + floor(random() * 30)::int] || a[1 + floor(random() * 30)::int] || a[1 + floor(random() * 30)::int] as last_name,
       p[1 + floor(random() * 6)::int] || ' หอผู้ป่วย ' || (1 + floor(random() * 200)::int) as rest
from generate_series(1, 100000) i, syl;
create table v.raw as
select *, normalize('n' || lpad(id::text, 6, '0') || ' ' || first_name || ' ' || last_name || ' ' || rest, NFKC) as t from v.src;
create table v.folded as select *, v.fold(t) as tf from v.raw;
create index on v.raw using gin (t gin_trgm_ops);
create index on v.folded using gin (tf gin_trgm_ops);
create index on v.raw (first_name collate "th-x-icu", last_name collate "th-x-icu", id);
create index on v.folded (first_name collate "th-x-icu", last_name collate "th-x-icu", id);
analyze v.raw; analyze v.folded;

create function v.ms(q text) returns numeric language plpgsql as $$
declare t0 timestamptz; r numeric[] := '{}';
begin
  for i in 1..7 loop
    t0 := clock_timestamp(); execute q;
    r := r || round(extract(epoch from clock_timestamp() - t0)::numeric * 1000, 1);
  end loop;
  return (select percentile_disc(0.5) within group (order by x) from unnest(r) x);
end $$;
-- folded variant: the index narrows on tf, then t is checked so the result is identical to the raw variant
create function v.cond(terms text, use_fold boolean) returns text language sql as $$
  select string_agg(case when use_fold then format('tf like %L and t like %L', '%' || v.fold(normalize(w, NFKC)) || '%', '%' || normalize(w, NFKC) || '%')
                         else format('t like %L', '%' || normalize(w, NFKC) || '%') end, ' and ')
  from unnest(string_to_array(terms, ' ')) w $$;
create function v.matches(tbl text, c text) returns bigint language plpgsql as $$
declare n bigint; begin execute format('select count(*) from v.%I where %s', tbl, c) into n; return n; end $$;

\echo '== median of 7 runs in ms at 100,000 rows (count = total, page = first 25 sorted by name)'
select q.label, v.matches('raw', r.c) as raw_rows, v.matches('folded', f.c) as fold_rows,
       v.ms('select count(*) from v.raw where ' || r.c) as raw_count_ms,
       v.ms('select count(*) from v.folded where ' || f.c) as fold_count_ms,
       v.ms('select id from v.raw where ' || r.c || ' order by first_name collate "th-x-icu", last_name collate "th-x-icu", id limit 25') as raw_page_ms,
       v.ms('select id from v.folded where ' || f.c || ' order by first_name collate "th-x-icu", last_name collate "th-x-icu", id limit 25') as fold_page_ms
from (values (1, 'tone mark: แก้ว', 'แก้ว'), (2, 'short + tone: น้ำ', 'น้ำ'), (3, 'two words', 'น้ำทิพย์ กล้า'), (4, 'no marks: มณีดาว', 'มณีดาว'),
             (5, 'two letters: สม', 'สม'), (6, 'staff code', 'n012345'), (7, 'no match', 'ฮฮฮฮ'), (8, 'common position', 'พยาบาล')) q(n, label, terms),
     lateral (select v.cond(q.terms, false)) r(c), lateral (select v.cond(q.terms, true)) f(c)
order by q.n;
\echo '== plans for the short term with a tone mark'
explain (analyze, buffers, costs off, timing off, summary off) select count(*) from v.raw where t like '%' || normalize('น้ำ', NFKC) || '%';
explain (analyze, buffers, costs off, timing off, summary off) select count(*) from v.folded
where tf like '%' || v.fold(normalize('น้ำ', NFKC)) || '%' and t like '%' || normalize('น้ำ', NFKC) || '%';
\echo '== index and table size'
select relname, pg_size_pretty(pg_relation_size(oid)) as size from pg_class
where relnamespace = 'v'::regnamespace and relname in ('raw', 'folded', 'raw_t_idx', 'folded_tf_idx') order by 1;
rollback;
