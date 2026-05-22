# Title
Student Certificate Management

# Description
A decentralized application (dApp) built on the Stellar network to issue and verify student certificates on-chain. This project ensures that academic credentials are tamper-proof, permanently recorded, and easily verifiable by anyone without relying on a centralized database.

# Features
- **Issue Certificate:** Authorized admins can issue a specific course certificate directly to a student's wallet address.
- **Verify Certificate:** Anyone can independently verify the certificate status of a specific student using their wallet address.

# Contract
**Contract Link:** 
[Insert your contract link from Stellar Expert here, e.g., https://stellar.expert/explorer/testnet/contract/CBT5F3UMMV3MVWAU34YCIKXB6AMDAO7YXU3P2FITUVACVAFGRMZVYA5X?filter=history]

**Contract Screenshots:**

*Deploy Contract:*
[Insert screenshot of your contract deployment here]

*Invoke Contract:*
[Insert screenshot of your contract invocation here]

*(Note: Drag and drop or paste your screenshots directly into the GitHub editor to automatically generate the image links)*

# Future scopes
- Implement an access control system to allow multiple authorized institutions to issue certificates.
- Develop a full-stack frontend interface where students can connect their wallets and view a visual representation of their digital degrees.
- Support issuing multiple distinct course certificates to a single student address.

# Profile
**Name:** Truong Bao Thien An
**Role:** Blockchain Beginner
**GitHub:** https://github.com/tb-tian/First_BlockChain

---

## Project Structure

This repository uses the recommended structure for a Soroban project:

```text
.
├── contracts
│   └── student_certificate
│       ├── src
│       │   ├── lib.rs
│       │   └── test.rs
│       └── Cargo.toml
├── Cargo.toml
└── README.md