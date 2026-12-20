-- V-02, V-03: Thai sorting, normalisation and trigrams. Everything is rolled back.
-- Names below are invented sample words, not personnel data.
\pset pager off
begin;
create extension if not exists pg_trgm with schema extensions;
set local search_path = public, extensions;
create schema v;
create collation v.th_icu (provider = icu, locale = 'th-TH');

\echo '== V-02 sort order: ICU Thai vs C (expected dictionary order: ก ขจร เกษม ... by consonant)'
with w(t) as (values ('เกษม'), ('กมล'), ('แก้ว'), ('ขจร'), ('ไกร'), ('ใจดี'), ('จันทร์'), ('โกวิท'), ('อารี'), ('เอก'))
select (select string_agg(t, ' < ' order by t collate v.th_icu) from w) as icu_th,
       (select string_agg(t, ' < ' order by t collate "C") from w) as c_order;

\echo '== V-03 trigrams extracted from Thai words'
select t, show_trgm(t) as trigrams, cardinality(show_trgm(t)) as n
from (values ('สมศักดิ์'), ('น้ำทิพย์'), ('กิ่งแก้ว'), ('พยาบาลวิชาชีพ'), ('somsak')) x(t);

\echo '== normalisation: sara am (U+0E33) vs nikhahit + sara aa (U+0E4D U+0E32)'
select normalize(U&'\0E33', NFKC) = normalize(U&'\0E4D\0E32', NFKC) as nfkc_unifies_sara_am,
       normalize(U&'\0E33', NFC)  = normalize(U&'\0E4D\0E32', NFC)  as nfc_unifies_sara_am,
       length(normalize(U&'\0E33', NFKC)) as nfkc_len;

\echo '== normalisation: tone mark order with sara am, e.g. น + ้ + ำ vs น + ํ + ้ + า'
select normalize(U&'\0E19\0E49\0E33', NFKC) = normalize(U&'\0E19\0E4D\0E49\0E32', NFKC) as nfkc_unifies_tone_order,
       to_json(normalize(U&'\0E19\0E49\0E33', NFKC))::text as a,
       to_json(normalize(U&'\0E19\0E4D\0E49\0E32', NFKC))::text as b,
       encode(convert_to(normalize(U&'\0E19\0E49\0E33', NFKC), 'UTF8'), 'hex') as a_hex,
       encode(convert_to(normalize(U&'\0E19\0E4D\0E49\0E32', NFKC), 'UTF8'), 'hex') as b_hex;

\echo '== \s in regexes: no-break space (U+00A0) and zero-width space (U+200B)'
select 'nbsp' as ch, U&'\00A0' ~ '\s' as matches_s, normalize(U&'\00A0', NFKC) = ' ' as nfkc_to_space
union all select 'zwsp', U&'\200B' ~ '\s', normalize(U&'\200B', NFKC) = ' ';
rollback;
