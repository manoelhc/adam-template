# JWT Authentication Example

This document explains how to use JWT authentication in your adam-template application.

## Generating JWT Tokens

You can use the following Rust code to generate JWT tokens:

```rust
use jsonwebtoken::{encode, EncodingKey, Header};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
struct Claims {
    sub: String,  // Subject (user ID)
    exp: usize,   // Expiration time
}

fn generate_token(user_id: &str, secret: &str) -> Result<String, jsonwebtoken::errors::Error> {
    let expiration = chrono::Utc::now()
        .checked_add_signed(chrono::Duration::hours(24))
        .expect("valid timestamp")
        .timestamp() as usize;
    
    let claims = Claims {
        sub: user_id.to_owned(),
        exp: expiration,
    };
    
    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes())
    )
}
```

## Using the JWT Middleware

1. Uncomment the protected route example in `src/main.rs`:

```rust
.route("/api/protected", get(protected_handler))
    .layer(axum::middleware::from_fn(middleware::jwt_auth))
```

2. Create a protected handler:

```rust
async fn protected_handler(
    Extension(claims): Extension<Claims>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    Ok(Json(serde_json::json!({
        "message": "This is a protected endpoint",
        "user_id": claims.sub
    })))
}
```

## Testing JWT Authentication

### Using curl:

```bash
# Generate a token (you'll need to implement a login endpoint or use a script)
TOKEN="your_jwt_token_here"

# Make a request with the token
curl -H "Authorization: Bearer $TOKEN" http://localhost:3000/api/protected
```

### Using Python:

```python
import requests
import jwt
import datetime

# Generate token
secret = "change-this-secret-in-production"
payload = {
    "sub": "user123",
    "exp": datetime.datetime.utcnow() + datetime.timedelta(hours=24)
}
token = jwt.encode(payload, secret, algorithm="HS256")

# Make authenticated request
headers = {"Authorization": f"Bearer {token}"}
response = requests.get("http://localhost:3000/api/protected", headers=headers)
print(response.json())
```

### Using JavaScript/Node.js:

```javascript
const jwt = require('jsonwebtoken');
const axios = require('axios');

// Generate token
const secret = 'change-this-secret-in-production';
const payload = {
    sub: 'user123',
    exp: Math.floor(Date.now() / 1000) + (24 * 60 * 60)
};
const token = jwt.sign(payload, secret);

// Make authenticated request
axios.get('http://localhost:3000/api/protected', {
    headers: {
        'Authorization': `Bearer ${token}`
    }
})
.then(response => console.log(response.data))
.catch(error => console.error(error));
```

## Creating a Login Endpoint

Here's an example of how to add a login endpoint:

```rust
use axum::{Json, http::StatusCode};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
struct LoginRequest {
    username: String,
    password: String,
}

#[derive(Serialize)]
struct LoginResponse {
    token: String,
}

async fn login(
    Json(payload): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, StatusCode> {
    // In production, validate credentials against database
    if payload.username == "demo" && payload.password == "password" {
        let secret = std::env::var("JWT_SECRET")
            .unwrap_or_else(|_| "change-this-secret-in-production".to_string());
        
        let expiration = chrono::Utc::now()
            .checked_add_signed(chrono::Duration::hours(24))
            .expect("valid timestamp")
            .timestamp() as usize;
        
        let claims = Claims {
            sub: payload.username,
            exp: expiration,
        };
        
        let token = encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(secret.as_bytes())
        ).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
        
        Ok(Json(LoginResponse { token }))
    } else {
        Err(StatusCode::UNAUTHORIZED)
    }
}
```

Add the route in `src/main.rs`:

```rust
.route("/api/login", post(login))
```

## Security Best Practices

1. **Use strong secrets**: Change the default `JWT_SECRET` in production
2. **Use HTTPS**: Always use HTTPS in production to prevent token interception
3. **Short expiration times**: Use reasonable expiration times (e.g., 15 minutes to 24 hours)
4. **Refresh tokens**: Implement refresh tokens for better security
5. **Token revocation**: Consider implementing token blacklisting for logout
6. **Validate claims**: Always validate token claims on the server side

## Troubleshooting

### "Unauthorized" error
- Check that the token is valid and not expired
- Verify the JWT secret matches between token generation and validation
- Ensure the Authorization header format is correct: `Bearer <token>`

### Token expired
- Generate a new token with a future expiration time
- Implement token refresh mechanism
