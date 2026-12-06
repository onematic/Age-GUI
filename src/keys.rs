//! Tipos de clave distintos (patrón Newtype).
//! Impiden mezclar accidentalmente claves age y de firma, o públicas y privadas.

use serde::{Deserialize, Serialize};
use std::fmt;
use std::ops::Deref;

macro_rules! key_newtype {
    ($name:ident, $doc:expr) => {
        #[doc = $doc]
        #[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(String);

        impl $name {
            pub fn new(s: impl Into<String>) -> Self {
                Self(s.into())
            }

            pub fn as_str(&self) -> &str {
                &self.0
            }

            pub fn as_mut_string(&mut self) -> &mut String {
                &mut self.0
            }

            pub fn is_empty(&self) -> bool {
                self.0.is_empty()
            }

            pub fn clear(&mut self) {
                self.0.clear();
            }

            pub fn trim(&self) -> &str {
                self.0.trim()
            }
        }

        impl Deref for $name {
            type Target = str;
            fn deref(&self) -> &str {
                &self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }

        impl From<String> for $name {
            fn from(s: String) -> Self {
                Self(s)
            }
        }

        impl From<&str> for $name {
            fn from(s: &str) -> Self {
                Self(s.to_string())
            }
        }

        impl AsRef<str> for $name {
            fn as_ref(&self) -> &str {
                &self.0
            }
        }
    };
}

key_newtype!(AgePublicKey, "Clave pública age (recipiente).");
key_newtype!(AgePrivateKey, "Clave privada age (AGE-SECRET-KEY).");
key_newtype!(SigningPublicKey, "Clave pública de firma Ed25519 (base64).");
key_newtype!(SigningPrivateKey, "Clave privada de firma Ed25519 (base64).");
