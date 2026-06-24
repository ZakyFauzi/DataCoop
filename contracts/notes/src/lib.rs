#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, symbol_short, Address, Env, String, Symbol, Vec};

#[contracttype]
#[derive(Clone, Debug)]
pub struct DataContribution {
    pub contributor: Address,
    pub data_hash: String,
    pub shares: u32,
}

#[contracttype]
#[derive(Clone, Debug)]
pub struct CoopState {
    pub total_shares: u32,
    pub accumulated_revenue: i128,
}

const CONTRIB_KEY: Symbol = symbol_short!("DATA_CON");
const COOP_KEY: Symbol = symbol_short!("COOP_ST");

#[contract]
pub struct DataCoopContract;

#[contractimpl]
impl DataCoopContract {
    pub fn get_contributions(env: Env) -> Vec<DataContribution> {
        env.storage().instance().get(&CONTRIB_KEY).unwrap_or(Vec::new(&env))
    }

    pub fn get_coop_state(env: Env) -> CoopState {
        env.storage().instance().get(&COOP_KEY).unwrap_or(CoopState { total_shares: 0, accumulated_revenue: 0 })
    }

    pub fn contribute_data(env: Env, contributor: Address, data_hash: String, shares: u32) -> String {
        contributor.require_auth();

        let mut list: Vec<DataContribution> = env.storage().instance().get(&CONTRIB_KEY).unwrap_or(Vec::new(&env));
        let contribution = DataContribution {
            contributor,
            data_hash,
            shares,
        };

        list.push_back(contribution);
        env.storage().instance().set(&CONTRIB_KEY, &list);

        let mut state = env.storage().instance().get(&COOP_KEY).unwrap_or(CoopState { total_shares: 0, accumulated_revenue: 0 });
        state.total_shares += shares;
        env.storage().instance().set(&COOP_KEY, &state);

        String::from_str(&env, "Data contribution successfully registered")
    }

    pub fn buy_dataset(env: Env, buyer: Address, amount: i128) -> String {
        buyer.require_auth();

        let mut state = env.storage().instance().get(&COOP_KEY).unwrap_or(CoopState { total_shares: 0, accumulated_revenue: 0 });
        state.accumulated_revenue += amount;
        env.storage().instance().set(&COOP_KEY, &state);

        String::from_str(&env, "Dataset purchased, revenues collected")
    }

    pub fn distribute_proceeds(env: Env, admin: Address) -> String {
        admin.require_auth();

        let mut state = env.storage().instance().get(&COOP_KEY).unwrap_or(CoopState { total_shares: 0, accumulated_revenue: 0 });
        if state.accumulated_revenue == 0 || state.total_shares == 0 {
            return String::from_str(&env, "No proceeds to distribute");
        }

        let list: Vec<DataContribution> = env.storage().instance().get(&CONTRIB_KEY).unwrap_or(Vec::new(&env));
        for i in 0..list.len() {
            let item = list.get(i).unwrap();
            let _payout = (state.accumulated_revenue * (item.shares as i128)) / (state.total_shares as i128);
            // In production, token transfer contract call happens here
        }

        state.accumulated_revenue = 0;
        env.storage().instance().set(&COOP_KEY, &state);

        String::from_str(&env, "Proceeds distributed successfully")
    }
}

mod test;
