
pub fn login(creds: models::Credential) {
    // login logic
    crate::database::get_user(); // crate -->is root        root/data/get_user 
} // we can use super also     super --> like cd..      super::database::get_user()

pub mod models; // mod inside mod
