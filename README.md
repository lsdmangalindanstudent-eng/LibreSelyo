# 📚 LibreSelyo

**LibreSelyo** is a decentralized peer-to-peer textbook marketplace dApp designed for Filipino university students. It addresses campus marketplace fraud (common on unsecured social media groups) by utilizing secure, time-locked Soroban smart contracts on the Stellar network to custody stablecoin payments (`PHPC` or `USDC`) until physical handoffs are verified at campus meetup spots.

---

## 🇵🇭 Problem & Local Context
University students in dense Metro Manila hubs (e.g., the University Belt in Sampaloc, DLSU Taft, or UP Diliman) spend thousands of pesos each semester on heavy reference books. To save money, they rely heavily on secondhand student-to-student sales via online marketplaces. However, students frequently fall victim to:
1. **Ghosting / Scams:** Buyers sending cash via local e-wallets upfront to "reserve" a book, only for the seller to block them and disappear.
2. **Infinite Lockups:** Non-custodial or poorly written escrows that can leave a student's allowance trapped in a contract forever if one party drops out.

### The Solution
LibreSelyo provides a trustless, time-bound escrow loop. Sellers lock in the trade details, buyers fund the trade using stablecoins, and a built-in safety timeout ensures that if a seller ghosts the library meetup, the buyer can safely reclaim their money.

---

## ⚙️ Stellar Features Used

* **Soroban Smart Contracts:** Controls state transitions (`Listed` $\rightarrow$ `Funded` $\rightarrow$ `Completed` or `Refunded`) without middlemen.
* **Stellar Asset Contract Framework (`token::Client`):** Handles seamless, low-cost native transfers of local fiat-backed stablecoins like **PHPC** or **USDC**.
* **Persistent Ledger Storage:** Securely keeps track of transaction state records across school semesters.
* **Time-Bound Expiry Limits:** Uses Stellar’s on-chain ledger timestamp arrays to enforce safe refund windows.

---
## Contract ID:
CBLQVL7YBBPON7BHIKPPMKRKFGGYBFNDKUO6J2VIELY5YF3LA6ECKDNT
![Application Screenshot](123.png)


## 🛠️ Project Structure

```text
libre_selyo/
├── Cargo.toml        # Optimized release parameters for 64KB target builds
└── src/
    ├── lib.rs        # Core Escrow Smart Contract matching time-bound protections
    └── test.rs       # Complete Unit Test framework adjusting for 7-decimal places
