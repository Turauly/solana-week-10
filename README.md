# Неделя 10 · CPI и вывод из vault · RPC-дашборд

Сквозной проект «Liquidity Vault». **CPI (Cross-Program Invocation)** — вызов одной программы из
другой. Vault сам не умеет двигать токены: он «просит» Token Program.

## Что сделано (поверх недель 8–9)

Инструкция `withdraw(shares)` — [`withdraw.rs`](programs/liquidity_vault/src/instructions/withdraw.rs):

1. Пользователь говорит, сколько share возвращает.
2. Программа считает долю: `shares × total_assets ÷ total_shares` ([`math.rs`](programs/liquidity_vault/src/math.rs)).
3. **Share пользователя сжигаются** — CPI `Token::burn`, подписывает **пользователь**.
4. **Токены из хранилища переводятся пользователю** — CPI `Token::transfer`, подписывает **программа от имени PDA** (`invoke_signed` с seeds `["authority", vault_state, bump]`).

## CPI-вызовы в транзакции вывода

Транзакция: [5sABQS…](https://explorer.solana.com/tx/5sABQSoFkodUd1YHw7bP6phHJpA1ZxbXf3zXxZP83J4pfqz2KX2uWU3YhZcppZRcE7t5SJ3rcHkHmtiAuCTLwE3S?cluster=devnet) (200 share → 200 A).
В Explorer → **Inner Instructions** у инструкции `Liquidity Vault: Withdraw`:

| # | Inner instruction | Кто подписывает | Что происходит |
|---|---|---|---|
| 1 | `Token Program: Burn` | пользователь (подпись передаётся по цепочке) | сжигается 200 share |
| 2 | `Token Program: Transfer` | PDA `authority` (подписывает программа) | 200 A из `deposit_vault` пользователю |

Полный вывод 5800 share → 5795.02 A: [3CN1RK…](https://explorer.solana.com/tx/3CN1RKUhHnYUUyrFY4A7Y5pkd1iXxHiDtZgV7cMv2uX4LSmKKQHrUYpPgpfktfXzbF5W86ntgpdk21vJG8FuAfqp?cluster=devnet).

Скрипт: `npx ts-node scripts/w10_withdraw.ts --shares 200`.

> В devnet задеплоена итоговая версия программы (недели 8–13) по тому же адресу; инструкции этой недели — её часть.

## Тесты (localnet)

[`tests/vault.ts`](tests/vault.ts) — 9 тестов недель 8–10, в том числе:
вывод возвращает долю с доходом, нельзя вывести больше своих share, **чужой не может выводить через карточку Alice** (ConstraintSeeds).

## Задание силлабуса «RPC, API и blockchain data» — дашборд

[`dashboard/`](dashboard/) — веб-дашборд на чистом JSON-RPC: баланс SOL, SPL и Token-2022 токены,
последние транзакции (статус, программы, комиссия), активность программы по часам, метрики сети (слот, эпоха, TPS).

```bash
cd dashboard && npm install && npm run dev   # http://localhost:5173
```

## Схема аккаунтов

```mermaid
flowchart TB
  subgraph prog["Программа liquidity_vault"]
    VS["VaultState (PDA)<br/>seeds: vault, deposit_mint"]
    AUTH["authority (PDA без данных)<br/>seeds: authority, vault_state<br/>подписывает за vault"]
    UA["UserAccount (PDA)<br/>seeds: user, vault_state, user"]
  end
  SM["share_mint (PDA)<br/>mint authority = authority"]
  DV["deposit_vault (PDA, токен A)<br/>owner = authority"]
  VS --> AUTH
  AUTH -- mint_to --> SM
  AUTH -- владеет --> DV
  UA -. "1 на пользователя" .-> VS
```

| Аккаунт | Seeds | Кто владеет / подписывает | Что хранит | Devnet |
|---|---|---|---|---|
| `VaultState` | `["vault", deposit_mint]` | программа | admin, токен A, share-mint, хранилище, сколько внесено | [`A3avaR…`](https://explorer.solana.com/address/A3avaRMHCbipxyw2jajvxEab3Qp3EdP4LK4BgCBSdWtc?cluster=devnet) |
| `authority` | `["authority", vault_state]` | **только программа** (`invoke_signed`) | ничего — «подпись» vault | [`CxK7SM…`](https://explorer.solana.com/address/CxK7SMFHcv6b2MwSG2eDBQpJD243vfFGhyEKqDGbTLgU?cluster=devnet) |
| `share_mint` | `["share_mint", vault_state]` | mint authority = `authority` | share-токен | [`Bn6ff8…`](https://explorer.solana.com/address/Bn6ff89gapyyg23NDUpTBb5v3XG2pnWaFdbeWFRvX9B?cluster=devnet) |
| `deposit_vault` | `["deposit_vault", vault_state]` | owner = `authority` | токены A | [`Cc1fVC…`](https://explorer.solana.com/address/Cc1fVCBboZ32hnTM1V1coeYVxqhzv16PDNcEH8bYiD3U?cluster=devnet) |
| `UserAccount` | `["user", vault_state, user]` | программа | сколько пользователь внёс / вывел | [`4CmxVP…`](https://explorer.solana.com/address/4CmxVPVd6fFS3pcJc2XGH1TL4ZDbT2DPd7ES7Dht5Buy?cluster=devnet) |

Программа в devnet: [`BtVPg6QESSwC4MBzWLYmwQsqK9ux4isyypX2RboUDuer`](https://explorer.solana.com/address/BtVPg6QESSwC4MBzWLYmwQsqK9ux4isyypX2RboUDuer?cluster=devnet) ·
токен A: [`BKYCbW…`](https://explorer.solana.com/address/BKYCbWsRhUqUBescSoGn2dJ3nJTffJpvcqr1DRue13z8?cluster=devnet)

## Проверьте себя

**Что такое CPI и зачем он нужен?** Вызов одной программы из другой. Программа пользуется готовыми программами (токены, биржи) и не пишет всё с нуля.

**Когда подписывает пользователь, а когда программа?** Двигаются токены пользователя (burn его share) — подпись пользователя «передаётся» в CPI. Двигаются токены vault — подписывает программа от имени PDA через `invoke_signed`.

**Почему администратор не может забрать токены своей подписью?** Владелец хранилища — PDA, а не админ. Подпись за PDA может дать только программа, и в ней нет инструкции, которая переводила бы токены vault на произвольный адрес.

## Как запустить

Сборка — в WSL Ubuntu (Anchor под Windows работает плохо). Инструменты: Rust, Solana CLI 2.1.21, Anchor CLI 0.31.1, Node 22.

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
sh -c "$(curl -sSfL https://release.anza.xyz/v2.1.21/install)"
cargo install --git https://github.com/coral-xyz/anchor --tag v0.31.1 anchor-cli --locked
solana-keygen new -o ~/.config/solana/id.json   # кошелёк живёт в WSL, не в репозитории
solana config set --url devnet
```

```bash
npm install
anchor build
anchor test                                   # тесты на локальном валидаторе
anchor deploy --provider.cluster devnet       # деплой в devnet (нужно ~2.5 devnet SOL)
```

Devnet SOL: https://faucet.solana.com (вход через GitHub поднимает лимит) или `bash scripts/get-devnet-sol.sh`.

> Если `anchor build` ругается на `edition2024`: lock-файл должен быть собран под rustc 1.79
> (platform-tools Solana 2.1): `CARGO_RESOLVER_INCOMPATIBLE_RUST_VERSIONS=fallback cargo generate-lockfile && cargo update -p blake3 --precise 1.5.5`.

Ключи и seed-фразы в репозиторий не попадают (`.gitignore`). Работаем только в localnet / devnet.
