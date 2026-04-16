# Koperasi 3.0: Decentralized Resource Sharing

A blockchain-powered community platform built on the **Stellar Network** using **Soroban Smart Contracts**. This project aims to revolutionize how communities manage, share, and monetize underutilized assets through a transparent and decentralized ledger.

---

## 📌 Problem Statement
In many closed communities, such as university laboratories (e.g., Lab Prodigi) or student organizations (e.g., Alfath), many valuable resources—such as high-end printers, research tools, or specialized skills—remain **underutilized**. 

Currently, resource sharing in these environments faces several hurdles:
1. **Lack of Transparency:** No real-time record of who owns what or who is using what.
2. **Accountability Issues:** Difficulty in tracking maintenance and usage history.
3. **Inefficient Payments:** No easy way to handle micro-transactions for maintenance fees or rental costs without high banking fees.

## 🚀 Urgency
As we move towards a **Circular Economy (SDG 12: Responsible Consumption and Production)**, the "Ownership" model is shifting towards a "Sharing" model. 
* **Cost Efficiency:** Students and organizations can save costs by sharing high-value equipment.
* **Trustless System:** By using Smart Contracts, we eliminate the need for a central middleman, reducing the risk of fund mismanagement or favoritism.
* **Low-Cost Infrastructure:** Traditional payment systems are too expensive for micro-payments (e.g., paying $0.05 to print one page). Stellar’s ultra-low fees make this feasible.

## ✨ Key Features
* **Decentralized Asset Registry:** Register any physical or digital asset with clear ownership verified via Stellar Address.
* **Self-Sovereign Identity:** Users log in with their Web3 Wallets (e.g., Freighter), retaining full control over their data and assets.
* **Permissionless Maintenance:** Owners can toggle the availability of their resources in real-time (Maintenance/Available).
* **Cryptographic Security:** Built-in `require_auth()` ensures that only the rightful owner can modify or remove their assets from the cooperative.
* **Micro-Transaction Ready:** Integrated with Soroban for future implementation of automated rental payments and deposits.

---

## 🛠 Technical Stack
* **Blockchain:** Stellar Network
* **Smart Contract Engine:** Soroban
* **Language:** Rust
* **Development Environment:** Soroban CLI / Rust toolchain

## 📋 Smart Contract Overview
The contract handles the lifecycle of a resource:
1. `register_resource`: Minting a new asset entry in the community ledger.
2. `list_resources`: Fetching the state of all available assets.
3. `update_availability`: Real-time status management by the owner.
4. `remove_resource`: Secure deletion of assets from the active registry.

---

## 💡 Future Roadmap
- [ ] **Cross-Asset Payments:** Enabling users to pay for resources using any Stellar-based asset (USDC, IDR-T, etc.) via Path Payments.
- [ ] **Governance Module:** Community voting for major resource acquisitions.
- [ ] **Reputation System:** On-chain reputation scores for trustworthy borrowers.

---
## Screenshots
<img width="1920" height="1080" alt="image" src="https://github.com/user-attachments/assets/b265c221-fef3-4fe8-ae13-b367a570f3d0" />
<img width="1920" height="1080" alt="image" src="https://github.com/user-attachments/assets/86f0d5cd-2c75-4fcd-97b4-274b798963d6" />

---
Stellar ID: CDKGBBGKEKOVLNLTLZLGRPBQ52RHNJ2SJYSQIQH3BZYTYU42FGC56EW4
*Developed for the Stellar Community and the advancement of Decentralized Social Economies.*
