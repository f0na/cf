use base64::{engine::general_purpose::STANDARD as BASE64, Engine};
use hmac::{Hmac, Mac};
use sha2::Sha256;

type HmacSha256 = Hmac<Sha256>;

/// 使用 HMAC-SHA256 对密码进行哈希
pub fn hash_password(password: &str, secret: &str) -> String {
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes())
        .expect("HMAC can take key of any size");
    mac.update(password.as_bytes());
    let result = mac.finalize();
    BASE64.encode(result.into_bytes())
}

/// 验证密码
pub fn verify_password(password: &str, secret: &str, hash: &str) -> bool {
    let expected = hash_password(password, secret);
    expected == hash
}