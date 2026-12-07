# Requirement & Scope

> This project targets Dollar Cost Averaging at the Minimum Viable Product (MVP) stage. To keep the project
> scalable and simple, we will design it up to the point where a buy transaction is executed and recorded in the database.

- We can connect with Deribit Testnet to obtain ‘access_token’ and ‘refresh_token’ through the deribit API.
- We can fetch market data, including asset names and prices.
- We can fetch the account summary.
- The system can calculate the transaction amount based on market data and account summary.
- The one-time DCA service uses JSON-RPC over WebSocket. It budgets 100 USDT per run for a `BTC_USDT` spot buy, checks available USDT, and rounds the BTC quantity down using the instrument’s minimum trade amount.
- `cargo check --locked` checks the build. `cargo run --locked` submits one market buy to the configured `URL`. For the Testnet exercise, use `wss://test.deribit.com/ws/api/v2` and Testnet credentials. The temporary repository logs the exchange order ID. PostgreSQL persistence is planned for Phase 4.

## Out of scope

- Future enhancements for full DCA automation will be developed later.

### References

- [This is an external link to rust-book.cs.brown.edu](https://rust-book.cs.brown.edu/ch05-03-method-syntax.html)
- [This is an external link to doc.deribit.com](https://docs.deribit.com/#deribit-api-v2-1-1)
- [This is an external link to dhghomon.github.io](https://dhghomon.github.io/easy_rust/Chapter_25.html)
- [This is an external link to github.com/dovahcrow](https://github.com/dovahcrow/deribit-rs/tree/master)
