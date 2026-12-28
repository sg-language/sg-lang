//! Argon2id with 19 MB, 2 passes and one lane, what OWASP asks for at least.

use crate::shop::random_hex;
use argon2::password_hash::{PasswordHasher, PasswordVerifier};
use argon2::{Algorithm, Argon2, Params, Version};
use std::panic::resume_unwind;
use std::sync::Arc;
use tokio::sync::Semaphore;

/// The passwords worked on: two at a time, since each takes 19 MB.
pub struct Passwords {
    argon2: Argon2<'static>,
    turns: Arc<Semaphore>,
    /// The hash of a password nobody has, worked on for an address that has no account.
    pub nobody: String,
}

impl Passwords {
    pub fn new() -> Passwords {
        let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, Params::new(19456, 2, 1, None).expect("these are allowed"));
        let nobody = hash_of(&argon2, &random_hex());
        Passwords { argon2, turns: Arc::new(Semaphore::new(2)), nobody }
    }

    /// `$argon2id$v=19$m=19456,t=2,p=1$SALT$HASH`, its salt new.
    pub async fn hashed(&self, password: String) -> String {
        self.work(move |argon2| hash_of(argon2, &password)).await
    }

    /// Whether `kept` is a hash of `password`, compared in constant time.
    pub async fn verified(&self, kept: String, password: String) -> bool {
        self.work(move |argon2| argon2.verify_password(password.as_bytes(), kept.as_str()).is_ok()).await
    }

    /// Works on a thread of its own, so that no other request waits for it. The turn goes with the work, which goes on when its request is given up.
    async fn work<T: Send + 'static>(&self, work: impl FnOnce(&Argon2) -> T + Send + 'static) -> T {
        let turn = self.turns.clone().acquire_owned().await.expect("the turns are never closed");
        let argon2 = self.argon2.clone();
        let made = tokio::task::spawn_blocking(move || {
            let _turn = turn;
            work(&argon2)
        });
        made.await.unwrap_or_else(|e| resume_unwind(e.into_panic()))
    }
}

fn hash_of(argon2: &Argon2, password: &str) -> String {
    argon2.hash_password(password.as_bytes()).expect("a password has 200 bytes at most, and the system gives a salt").to_string()
}
