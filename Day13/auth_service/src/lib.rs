#![allow(dead_code, unused_variables)]

mod database;

pub mod auth_utiles;

pub fn authenticate(creds: auth_utiles::models::Credential) {
    if let database::Status::Connected = database::connect_to_database() {
        auth_utiles::login(creds);
    }
}
