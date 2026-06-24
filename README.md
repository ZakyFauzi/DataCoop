# DataCoop: Community AI Data Cooperative

**DataCoop** - A blockchain-powered community platform built on the **Stellar Network** using **Soroban Smart Contracts**. This project aims to restore data sovereignty by distributing dataset purchase revenues to contributing members.

---

## 📌 Problem Statement
AI corporations train models using community-created online content and datasets without compensating the original authors.

Currently, this issue faces several hurdles:
1. **Data Extraction:** Tech corporations scrape public data without rewarding creators.
2. **Lack of Collective Bargaining:** Individuals cannot sell their tiny data pieces alone.
3. **Opaque Sales:** Creators cannot track how much value their data generated.

## 🚀 Urgency
Data ownership is basic privacy. Providing proportional payouts to dataset contributors upon buyer acquisitions secures data compensation.
* **Proportional Rewards:** Pays contributors based on the volume of data they contributed.
* **Sovereign Cooperatives:** Safeguards community datasets via secure cryptography.

## ✨ Key Features
* **Proportional Rewards Distribution:** Revenue shares are split dynamically based on data points contributed.
* **Secure Hash Uploads:** Keeps raw datasets private while public hashes prove integrity.
* **Auditable Cooperatives:** Open list of dataset metadata.

---

## 🛠 Technical Stack
* **Blockchain:** Stellar Network
* **Smart Contract Engine:** Soroban
* **Language:** Rust
* **Development Environment:** Soroban CLI / Rust toolchain

## 📋 Smart Contract Overview
The contract handles dataset contributions, acquisitions, and proportional payouts:
1. `get_contributions()`: Fetch all registered data contributions.
2. `get_coop_state()`: Retrieve total shares and accumulated coop revenue.
3. `contribute_data(contributor, data_hash, shares)`: Register data contributions and claim cooperative shares.
4. `buy_dataset(buyer, amount)`: Process stablecoin dataset acquisitions.
5. `distribute_proceeds(admin)`: Distribute accumulated acquisition revenues to contributors proportionally.

---

## 💡 Future Roadmap
- [ ] **ZK-Data Validation:** Use ZK-proofs to verify data quality without exposing raw files.
- [ ] **IPFS Data Locks:** Store datasets securely in encrypted decentralized formats.
- [ ] **Dynamic Licensing Boards:** Allow cooperatives to set custom pricing based on buyer types.

---
## Screenshots
<img width="1920" height="1080" alt="image" src="screenshot.png" />

---
Stellar ID: GR3V3LC3Q5GATBP66M74OSO2MLAWEVA3EC2QCWGWY7ZC6DINH2G3ADVS
*Developed for the Stellar Community and the advancement of Decentralized Social Economies.*
