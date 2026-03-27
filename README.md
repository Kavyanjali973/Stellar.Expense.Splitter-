# Smart Expense Splitter (Stellar Soroban)

A decentralized expense splitting application built using **Stellar Soroban smart contracts**.  
It allows groups to track shared expenses, calculate balances automatically, and settle payments transparently on-chain.
<img width="1920" height="1020" alt="image" src="https://github.com/user-attachments/assets/a8d61d38-30d9-48b4-b04f-0227f93d7ccf" />


## Features

- Create groups with multiple users
- Add shared expenses
- Automatic equal splitting
- Real-time balance tracking
- Secure on-chain settlement
- Transparent and tamper-proof records

## How It Works

1. **Create Group**
   - Add multiple wallet addresses to a group

2. **Add Expense**
   - One user pays for the group
   - Contract splits the amount equally

3. **Balance Calculation**
   - Payer gets positive balance
   - Others get negative balance
   - 
4. **Settle Payments**
   - Users can settle debts directly
   - Balances update instantly on-chain

## Smart Contract Functions

- `create_group(group_id, members)`
- `add_expense(group_id, payer, amount)`
- `get_balance(group_id, user)`
- `settle(group_id, from, to, amount)`

## Security

- Uses `require_auth()` for transaction validation
- Only authorized users can update expenses or settle payments

## Tech Stack

- **Stellar Soroban**
- **Rust (Smart Contract)**
- Stellar CLI / Stellar Lab for interaction

## Demo Flow

1. Create a group with 3 users  
2. Add an expense (e.g., ₹300)  
3. View balances  
4. Settle payment  
5. Verify updated balances  

## Use Case

Perfect for:
- Friends splitting bills
- Trip expense tracking
- Roommates managing shared costs

## Future Improvements

- Unequal expense splitting  
- Token-based real payments  
- Frontend UI integration  
- Expense history tracking  

## Conclusion
This project demonstrates how blockchain can bring **transparency, automation, and trust** to everyday financial interactions like expense sharing.

## Contract Address
CCLY6LJAMP2P5I2MTCF2BMF5L34FBNLAZCAXOOUCJPWEL6AMBUIA6IGW
