use auth_service::auth_utiles::models::Credential;
use auth_service::authenticate;

fn main() {
    let creds = Credential {
        username: String::from("0xSecre"),
        password: String::from("Admin123"),
    };

    authenticate(creds);
}
