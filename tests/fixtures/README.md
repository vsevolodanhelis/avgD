# Fixtures for builtin sources

Static HTML snapshots of the official pages used by the builtin sources in
`sources/builtin/*.toml`. They are used by `crates/avgd-core/tests/fixtures.rs`
to verify selectors offline (no network, no robots/rate-limit side effects).

Captured: 2026-12-22 (UTC), via the same public URLs listed in each TOML, with
`Accept-Language: uk-UA,uk;q=0.9,en;q=0.8` and a Chrome-like `User-Agent`
(required by cvk.gov.ua; see `sources/builtin/cvk.toml`).

| Source id  | Rows | Fixture file     | Page |
|------------|-----:|------------------|------|
| nbu        | 13   | `nbu.html`       | https://bank.gov.ua/ua/about/structure |
| nazk       | 5    | `nazk.html`      | https://nazk.gov.ua/uk/team/ |
| cvk        | 15   | `cvk.html`       | https://www.cvk.gov.ua/sklad_cvk.html |
| vkksu      | 16   | `vkksu.html`     | https://www.vkksu.gov.ua/rubric/sklad-komisiyi |
| nrada      | 8    | `nrada.html`     | https://webportal.nrada.gov.ua/pro-natsionalnu-radu/ |
| hcj        | 21   | `hcj.html`       | https://hcj.gov.ua/page/sklad-vyshchoyi-rady-pravosuddya |
| rp         | 4    | `rp.html`        | https://rp.gov.ua/kerivnictvo |
| rp-cleni   | 2    | `rp-cleni.html`  | https://rp.gov.ua/cleni-raxunkovoyi-palati |

Total: 84 rows. For every row the fields `pib` (ПІБ) and `position` (Посада)
are non-empty; `ipn` (ІПН) and `dob` (Дата народження) are intentionally empty
because these pages do not publish them. `profile` is filled for 76 of 84 rows
(nrada does not publish personal profile links).

Manual completeness check (2026-12-22): the lists match the official pages —
e.g. NBU Council + Board (13 rows, with Andriy Pyshnyy listed twice: as NBU
Governor and as a member of the Council, hence 84 rows / 83 unique names),
NAZK leadership (5), CEC (15), VKKS (16), National Council (8), HCJ (21),
Accounting Chamber leadership (4) and members (2).

When a page layout changes: re-capture the affected fixture, update the
expected row count above and in `crates/avgd-core/tests/fixtures.rs`, and
re-run `cargo test -p avgd-core --test fixtures`.
