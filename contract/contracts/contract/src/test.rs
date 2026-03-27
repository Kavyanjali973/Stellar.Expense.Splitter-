#![no_std]
use soroban_sdk::{contract, contractimpl, Env, Address, Vec};

#[contract]
pub struct SplitContract;

#[contractimpl]
impl SplitContract {

    // Create group
    pub fn create_group(env: Env, group_id: u32, members: Vec<Address>) {
        // Store members
        env.storage().instance().set(&group_id, &members);

        // Initialize balances to 0
        for member in members.iter() {
            env.storage().instance().set(&(group_id, member), &0i32);
        }
    }

    // Add expense
    pub fn add_expense(env: Env, group_id: u32, payer: Address, amount: i32) {
        // AUTH: only payer can add their expense
        payer.require_auth();

        let members: Vec<Address> = env.storage().instance().get(&group_id).unwrap();
        let count = members.len() as i32;

        // Safety check
        if count == 0 {
            panic!("No members in group");
        }

        let share = amount / count;

        for member in members.iter() {
            let key = (group_id, member.clone());
            let bal: i32 = env.storage().instance().get(&key).unwrap_or(0);

            if member == payer {
                // payer gets back what others owe
                env.storage().instance().set(&key, &(bal + (amount - share)));
            } else {
                // others owe their share
                env.storage().instance().set(&key, &(bal - share));
            }
        }
    }

    // Get balance
    pub fn get_balance(env: Env, group_id: u32, user: Address) -> i32 {
        env.storage().instance().get(&(group_id, user)).unwrap_or(0)
    }

    // Settle payment
    pub fn settle(env: Env, group_id: u32, from: Address, to: Address, amount: i32) {
        // AUTH: only payer (debtor) can settle
        from.require_auth();

        let from_key = (group_id, from.clone());
        let to_key = (group_id, to.clone());

        let from_bal: i32 = env.storage().instance().get(&from_key).unwrap_or(0);
        let to_bal: i32 = env.storage().instance().get(&to_key).unwrap_or(0);

        // Update balances
        env.storage().instance().set(&from_key, &(from_bal + amount));
        env.storage().instance().set(&to_key, &(to_bal - amount));
    }
}