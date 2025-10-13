pub mod auth;

// Exported for use in applications that need JWT authentication
#[allow(unused_imports)]
pub use auth::jwt_auth;
