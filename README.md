# Stellar Book Rental

## Project Description

Stellar Book Rental is a simple decentralized application built on Stellar/Soroban that allows users to add, rent, return, and track books on-chain.

The project is designed as a beginner-friendly smart contract demo. It focuses on the basic flow of a rental product: a book owner adds a book, a user rents it, the contract stores the rental status, and the user can return the book later.

## Project Vision

The vision of this project is to explore how blockchain can be used for simple real-world rental services.

In the future, this idea can be expanded into a digital library system where students or community members can rent physical or digital books, track rental history, and make transparent payments through Stellar.

## Key Features

- Add a book on-chain
- View book details by book ID
- Rent an available book
- Prevent double rental
- Return a rented book
- Track current renter and rental status
- View rental information
- Include token contract in the rental flow
- Verify transactions on Stellar testnet


## Deployed Contract Details

Network: Stellar Testnet

Contract ID:

```text
CAUADKO4RAYWSOLBMXZDZ34OBWGFPZONCJUGQUDY36ZMZ6ZKHOHKMP5X

## Explorer Screenshot:
![screenshot](contract1.png)
<img width="1362" height="638" alt="image" src="https://github.com/user-attachments/assets/13929f46-5893-4b63-81f4-635c6d617e9e" />


## Future Scope

The current version of Stellar Book Rental focuses on basic rental logic and on-chain status tracking. In the next versions, the project can be improved with:

- Add full Stellar token payment for rental fees and deposits
- Add automatic deposit refund when a book is returned
- Add late return penalty based on rental duration
- Add due date tracking for each rental
- Add book categories and search/filter features
- Build a frontend UI for easier user interaction
- Build an admin dashboard for book owners or library managers
- Add user profile and rental history page
- Support multi-book rental in one transaction
- Add QR code flow for renting and returning books
