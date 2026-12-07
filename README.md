# Trading API

> This project targets Dollar Cost Averaging at the Minimum Viable Product (MVP) stage. To keep the project
> scalable and simple, we will design it up to the point where a buy transaction is executed and recorded in the database.

- We can connect with Deribit Testnet to obtain ‘access_token’ and ‘refresh_token’ through the deribit API.
- We can fetch market data, including asset names and prices.
- We can fetch the account summary.
- The system can calculate the transaction amount based on market data and account summary.
- The one-time DCA service uses JSON-RPC over WebSocket. It budgets 100 USDT per run for a `BTC_USDT` spot buy, checks available USDT, and rounds the BTC quantity down using the instrument’s minimum trade amount.
- `cargo run --locked` submits one market buy to the configured `URL` and saves the exchange order result in PostgreSQL. For local DCA exercises, set `URL=wss://test.deribit.com/ws/api/v2` and use Testnet credentials.

## Local PostgreSQL

Generate a local password with `openssl rand -hex 24`. Add these settings to the project’s `.env` file, replacing `YOUR_LOCAL_PASSWORD` with the same generated value in both places.

```dotenv
POSTGRES_PASSWORD=YOUR_LOCAL_PASSWORD
DATABASE_URL=postgresql://trading_api_dev:YOUR_LOCAL_PASSWORD@127.0.0.1:5432/trading_api
```

From the project root, start PostgreSQL and apply the migrations with the SQLx CLI.

```bash
docker compose up -d --wait postgres
sqlx migrate run
docker compose exec postgres psql -U trading_api_dev -d trading_api
```

For clients running on your Mac, connect to `127.0.0.1:5432` with database `trading_api`, user `trading_api_dev`, and the password from `.env`.

Run `SQLX_OFFLINE=true cargo check --locked` to check the build using the committed query metadata in `.sqlx/`. After changing a SQLx query, migrate the local database and refresh the metadata with `cargo sqlx prepare -- --locked`.

## Out of scope

- Future enhancements for full DCA automation will be developed later.

### References

- [This is an external link to rust-book.cs.brown.edu](https://rust-book.cs.brown.edu/ch05-03-method-syntax.html)
- [This is an external link to doc.deribit.com](https://docs.deribit.com/#deribit-api-v2-1-1)
- [This is an external link to dhghomon.github.io](https://dhghomon.github.io/easy_rust/Chapter_25.html)
- [This is an external link to github.com/dovahcrow](https://github.com/dovahcrow/deribit-rs/tree/master)
