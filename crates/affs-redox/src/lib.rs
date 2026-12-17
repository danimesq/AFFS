//! Redox Scheme adapter boundary.
//!
//! This crate intentionally contains no guessed redox-scheme API bindings yet.
//! It models provider-side handle lifecycle and translates the platform-neutral
//! operations that the eventual pinned Scheme implementation will call.
//! The real socket/packet loop is gated on selecting the exact Redox image and
//! matching redox-scheme/redox-syscall revisions.

use std::collections::BTreeMap;

use affs_core::{Error, HandleId, MemFs};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ProviderEvent {
    Close { provider_handle: HandleId },
    Detach,
}

#[derive(Default)]
pub struct HandleRegistry {
    client_to_provider: BTreeMap<u64, HandleId>,
}

impl HandleRegistry {
    pub fn insert(
        &mut self,
        client_token: u64,
        provider_handle: HandleId,
    ) -> Result<(), Error> {
        if self.client_to_provider.contains_key(&client_token) {
            return Err(Error::AlreadyExists);
        }
        self.client_to_provider.insert(client_token, provider_handle);
        Ok(())
    }

    pub fn resolve(&self, client_token: u64) -> Result<HandleId, Error> {
        self.client_to_provider
            .get(&client_token)
            .copied()
            .ok_or(Error::InvalidHandle)
    }

    pub fn close(&mut self, client_token: u64, fs: &mut MemFs) -> Result<(), Error> {
        let provider = self
            .client_to_provider
            .remove(&client_token)
            .ok_or(Error::InvalidHandle)?;
        fs.close(provider)
    }

    /// Detach drops every provider handle exactly once.
    pub fn detach(&mut self, fs: &mut MemFs) {
        for (_, provider) in std::mem::take(&mut self.client_to_provider) {
            let _ = fs.close(provider);
        }
    }

    pub fn len(&self) -> usize {
        self.client_to_provider.len()
    }

    pub fn is_empty(&self) -> bool {
        self.client_to_provider.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use affs_core::{Credentials, Permissions};

    #[test]
    fn client_token_is_not_provider_handle_and_close_is_one_shot() {
        let mut fs = MemFs::new();
        let file = fs
            .create_file(
                1,
                "x",
                Credentials { uid: 0, gid: 0 },
                Permissions::new(0o6, 0, 0),
            )
            .unwrap();
        let provider = fs
            .open(file, Credentials { uid: 0, gid: 0 }, true, true)
            .unwrap();
        let mut registry = HandleRegistry::default();
        registry.insert(900, provider).unwrap();
        assert_eq!(registry.resolve(900), Ok(provider));
        registry.close(900, &mut fs).unwrap();
        assert_eq!(registry.resolve(900), Err(Error::InvalidHandle));
        assert_eq!(fs.handle_count(), 0);
    }

    #[test]
    fn detach_releases_all_registered_handles() {
        let mut fs = MemFs::new();
        let creds = Credentials { uid: 0, gid: 0 };
        let file = fs
            .create_file(1, "x", creds, Permissions::new(0o6, 0, 0))
            .unwrap();
        let a = fs.open(file, creds, true, false).unwrap();
        let b = fs.open(file, creds, true, false).unwrap();
        let mut registry = HandleRegistry::default();
        registry.insert(1, a).unwrap();
        registry.insert(2, b).unwrap();
        registry.detach(&mut fs);
        assert!(registry.is_empty());
        assert_eq!(fs.handle_count(), 0);
    }
}
