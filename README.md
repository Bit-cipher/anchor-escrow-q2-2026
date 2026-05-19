# anchor-escrow-q2-2026

A decentralized escrow smart contract built with Anchor on Solana.

This project enables secure peer-to-peer asset exchange using Program Derived Addresses (PDAs), removing the need for centralized intermediaries during transactions.

---

## Features

The escrow program supports three core instructions:

-  **Make**
  - Initializes an escrow agreement
  - Locks assets into a vault PDA
  - Stores escrow terms and participants

-  **Take**
  - Allows another user to accept the escrow
  - Atomically exchanges assets between both parties
  - Ensures secure settlement through program validation

-  **Refund**
  - Returns locked assets back to the maker
  - Can be triggered if the escrow is canceled or unfulfilled
  - Safely closes escrow-related accounts

---

##  Tech Stack

- Anchor Framework
- Rust
- Solana
- Solana CLI `v3.1.15 (Agave)`
- LiteSVM
- TypeScript / Node.js

---

##  Testing Environment

This project uses **LiteSVM** for lightweight and fast local testing instead of `solana-test-validator`.

Benefits include:
- Faster test execution
- Lightweight runtime simulation
- Efficient development workflow

---

##  Running Tests

Execute tests using:

```bash
anchor test