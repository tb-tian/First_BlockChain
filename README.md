<img width="1919" height="928" alt="Screenshot from 2026-06-02 10-55-09" src="https://github.com/user-attachments/assets/d9eaf5f8-ee93-4508-88af-9b011e7d3b5e" /># Title
Student Certificate Management

# Description
A decentralized application (dApp) built on the Stellar network to issue and verify student certificates on-chain. This project ensures that academic credentials are tamper-proof, permanently recorded, and easily verifiable by anyone without relying on a centralized database.

# Features
- **Issue Certificate:** Authorized admins can issue a specific course certificate directly to a student's wallet address.
- **Verify Certificate:** Anyone can independently verify the certificate status of a specific student using their wallet address.

# Contract
**Contract Link:** 
https://stellar.expert/explorer/testnet/tx/b73fbc45997bacbe91585f02de7098005ff3388de1d67af50d06a71c4caeef91


**Contract Screenshots:**

*Deploy Contract:*
<img width="1919" height="928" alt="Screenshot from 2026-06-02 10-55-09" src="https://github.com/user-attachments/assets/8145f53d-e68d-4377-934f-fcac03e0c4a0" />

*Invoke Contract:*
<img width="1919" height="928" alt="image" src="https://github.com/user-attachments/assets/83296caa-1ae3-48d2-ba37-fa01b82dcb6a" />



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
