#![no_std]

use soroban_sdk::{
    contract, contractimpl, contracttype, symbol_short, token, Address, Env, String, Vec,
};

#[contracttype]
#[derive(Clone)]
pub struct Book {
    pub id: u32,
    pub title: String,
    pub owner: Address,
    pub daily_price: i128,
    pub deposit: i128,
    pub is_rented: bool,
    pub current_renter: Option<Address>,
    pub total_rentals: u32,
}

#[contracttype]
#[derive(Clone)]
pub struct RentalInfo {
    pub book_id: u32,
    pub renter: Address,
    pub start_day: u64,
    pub duration_days: u32,
    pub total_price: i128,
    pub is_active: bool,
}

#[contracttype]
pub enum DataKey {
    Book(u32),
    Rental(u32),
    RentalHistory(u32),
}

#[contract]
pub struct BookRentalContract;

#[contractimpl]
impl BookRentalContract {
    pub fn add_book(
        env: Env,
        owner: Address,
        book_id: u32,
        title: String,
        daily_price: i128,
        deposit: i128,
    ) -> Book {
        owner.require_auth();

        if daily_price <= 0 {
            panic!("Daily price must be greater than 0");
        }

        if deposit < 0 {
            panic!("Deposit cannot be negative");
        }

        let book_key = DataKey::Book(book_id);

        if env.storage().persistent().has(&book_key) {
            panic!("Book already exists");
        }

        let book = Book {
            id: book_id,
            title,
            owner,
            daily_price,
            deposit,
            is_rented: false,
            current_renter: None,
            total_rentals: 0,
        };

        env.storage().persistent().set(&book_key, &book);

        env.events().publish(
            (symbol_short!("book_add"), book_id),
            book.clone(),
        );

        book
    }

    pub fn get_book(env: Env, book_id: u32) -> Book {
        let book_key = DataKey::Book(book_id);

        env.storage()
            .persistent()
            .get(&book_key)
            .unwrap_or_else(|| panic!("Book not found"))
    }

    pub fn rent_book(
        env: Env,
        renter: Address,
        token_contract: String,
        book_id: u32,
        start_day: u64,
        duration_days: u32,
    ) -> RentalInfo {
        renter.require_auth();

        if duration_days == 0 {
            panic!("Duration must be greater than 0");
        }

        let book_key = DataKey::Book(book_id);

        let mut book: Book = env
            .storage()
            .persistent()
            .get(&book_key)
            .unwrap_or_else(|| panic!("Book not found"));

        if book.is_rented {
            panic!("Book is already rented");
        }

        let total_price = book.daily_price * duration_days as i128 + book.deposit;

        let token_contract_address = Address::from_string(&token_contract);
let token_client = token::Client::new(&env, &token_contract_address);

        token_client.transfer(
            &renter,
            &book.owner,
            &total_price,
        );

        book.is_rented = true;
        book.current_renter = Some(renter.clone());
        book.total_rentals += 1;

        let rental = RentalInfo {
            book_id,
            renter: renter.clone(),
            start_day,
            duration_days,
            total_price,
            is_active: true,
        };

        env.storage().persistent().set(&book_key, &book);

        env.storage()
            .persistent()
            .set(&DataKey::Rental(book_id), &rental);

        let mut history: Vec<Address> = env
            .storage()
            .persistent()
            .get(&DataKey::RentalHistory(book_id))
            .unwrap_or_else(|| Vec::new(&env));

        history.push_back(renter.clone());

        env.storage()
            .persistent()
            .set(&DataKey::RentalHistory(book_id), &history);

        env.events().publish(
            (symbol_short!("rent"), book_id),
            rental.clone(),
        );

        rental
    }

    pub fn return_book(env: Env, renter: Address, book_id: u32) -> Book {
        renter.require_auth();

        let book_key = DataKey::Book(book_id);

        let mut book: Book = env
            .storage()
            .persistent()
            .get(&book_key)
            .unwrap_or_else(|| panic!("Book not found"));

        if !book.is_rented {
            panic!("Book is not currently rented");
        }

        match book.current_renter.clone() {
            Some(current_renter) => {
                if current_renter != renter {
                    panic!("Only the current renter can return this book");
                }
            }
            None => {
                panic!("No current renter found");
            }
        }

        let mut rental: RentalInfo = env
            .storage()
            .persistent()
            .get(&DataKey::Rental(book_id))
            .unwrap_or_else(|| panic!("Rental info not found"));

        rental.is_active = false;

        book.is_rented = false;
        book.current_renter = None;

        env.storage().persistent().set(&book_key, &book);

        env.storage()
            .persistent()
            .set(&DataKey::Rental(book_id), &rental);

        env.events().publish(
            (symbol_short!("returned"), book_id),
            book.clone(),
        );

        book
    }

    pub fn get_rental(env: Env, book_id: u32) -> RentalInfo {
        env.storage()
            .persistent()
            .get(&DataKey::Rental(book_id))
            .unwrap_or_else(|| panic!("Rental info not found"))
    }

    pub fn get_rental_history(env: Env, book_id: u32) -> Vec<Address> {
        env.storage()
            .persistent()
            .get(&DataKey::RentalHistory(book_id))
            .unwrap_or_else(|| Vec::new(&env))
    }

    pub fn is_available(env: Env, book_id: u32) -> bool {
        let book: Book = env
            .storage()
            .persistent()
            .get(&DataKey::Book(book_id))
            .unwrap_or_else(|| panic!("Book not found"));

        !book.is_rented
    }
}