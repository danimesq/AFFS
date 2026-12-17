//! Platform-independent AFFS logical core and volatile reference backend.
//!
//! This is an executable prototype, not a persistent filesystem or stable API.
//! Storage, journaling, durability and on-disk formats are deliberately absent.

use std::collections::BTreeMap;
use std::fmt;

pub type NodeId = u64;
pub type HandleId = u64;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Credentials {
    pub uid: u32,
    pub gid: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Permissions {
    pub owner: u8,
    pub group: u8,
    pub other: u8,
}

impl Permissions {
    pub const fn new(owner: u8, group: u8, other: u8) -> Self {
        Self {
            owner: owner & 0o7,
            group: group & 0o7,
            other: other & 0o7,
        }
    }

    fn allows(self, owner: bool, group: bool, bit: u8) -> bool {
        let mode = if owner {
            self.owner
        } else if group {
            self.group
        } else {
            self.other
        };
        mode & bit != 0
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NodeKind {
    Directory,
    File,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Metadata {
    pub id: NodeId,
    pub kind: NodeKind,
    pub uid: u32,
    pub gid: u32,
    pub permissions: Permissions,
    pub links: u32,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Error {
    NotFound,
    AlreadyExists,
    NotDirectory,
    IsDirectory,
    PermissionDenied,
    InvalidHandle,
    NotEmpty,
    RootMutation,
    HandleExhausted,
    InvalidName,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for Error {}

#[derive(Clone)]
struct Node {
    metadata: Metadata,
    children: BTreeMap<String, NodeId>,
    data: Vec<u8>,
}

#[derive(Clone, Copy)]
struct OpenHandle {
    node: NodeId,
    credentials: Credentials,
    readable: bool,
    writable: bool,
}

/// Volatile in-memory implementation used as the first executable reference backend.
pub struct MemFs {
    nodes: BTreeMap<NodeId, Node>,
    handles: BTreeMap<HandleId, OpenHandle>,
    next_node: NodeId,
    next_handle: HandleId,
}

impl Default for MemFs {
    fn default() -> Self {
        Self::new()
    }
}

impl MemFs {
    pub fn new() -> Self {
        let root = Node {
            metadata: Metadata {
                id: 1,
                kind: NodeKind::Directory,
                uid: 0,
                gid: 0,
                permissions: Permissions::new(0o7, 0o5, 0o5),
                links: 1,
            },
            children: BTreeMap::new(),
            data: Vec::new(),
        };
        Self {
            nodes: BTreeMap::from([(1, root)]),
            handles: BTreeMap::new(),
            next_node: 2,
            next_handle: 1,
        }
    }

    pub const fn root_id(&self) -> NodeId {
        1
    }

    fn permitted(node: &Node, credentials: Credentials, bit: u8) -> bool {
        credentials.uid == 0
            || node.metadata.permissions.allows(
                credentials.uid == node.metadata.uid,
                credentials.gid == node.metadata.gid,
                bit,
            )
    }

    fn valid_name(name: &str) -> bool {
        !name.is_empty()
            && name != "."
            && name != ".."
            && !name.contains('/')
            && !name.as_bytes().contains(&0)
    }

    pub fn create_dir(
        &mut self,
        parent: NodeId,
        name: &str,
        credentials: Credentials,
        permissions: Permissions,
    ) -> Result<NodeId, Error> {
        self.create_node(parent, name, credentials, permissions, NodeKind::Directory)
    }

    pub fn create_file(
        &mut self,
        parent: NodeId,
        name: &str,
        credentials: Credentials,
        permissions: Permissions,
    ) -> Result<NodeId, Error> {
        self.create_node(parent, name, credentials, permissions, NodeKind::File)
    }

    fn create_node(
        &mut self,
        parent: NodeId,
        name: &str,
        credentials: Credentials,
        permissions: Permissions,
        kind: NodeKind,
    ) -> Result<NodeId, Error> {
        if !Self::valid_name(name) {
            return Err(Error::InvalidName);
        }
        let parent_node = self.nodes.get(&parent).ok_or(Error::NotFound)?;
        if parent_node.metadata.kind != NodeKind::Directory {
            return Err(Error::NotDirectory);
        }
        if !Self::permitted(parent_node, credentials, 0o3) {
            return Err(Error::PermissionDenied);
        }
        if parent_node.children.contains_key(name) {
            return Err(Error::AlreadyExists);
        }
        let id = self.next_node;
        self.next_node = self
            .next_node
            .checked_add(1)
            .ok_or(Error::HandleExhausted)?;
        let node = Node {
            metadata: Metadata {
                id,
                kind,
                uid: credentials.uid,
                gid: credentials.gid,
                permissions,
                links: 1,
            },
            children: BTreeMap::new(),
            data: Vec::new(),
        };
        self.nodes.insert(id, node);
        self.nodes
            .get_mut(&parent)
            .ok_or(Error::NotFound)?
            .children
            .insert(name.to_owned(), id);
        Ok(id)
    }

    pub fn lookup(
        &self,
        parent: NodeId,
        name: &str,
        credentials: Credentials,
    ) -> Result<NodeId, Error> {
        let dir = self.nodes.get(&parent).ok_or(Error::NotFound)?;
        if dir.metadata.kind != NodeKind::Directory {
            return Err(Error::NotDirectory);
        }
        if !Self::permitted(dir, credentials, 0o1) {
            return Err(Error::PermissionDenied);
        }
        dir.children.get(name).copied().ok_or(Error::NotFound)
    }

    pub fn metadata(&self, id: NodeId) -> Result<Metadata, Error> {
        Ok(self
            .nodes
            .get(&id)
            .ok_or(Error::NotFound)?
            .metadata
            .clone())
    }

    pub fn open(
        &mut self,
        node: NodeId,
        credentials: Credentials,
        readable: bool,
        writable: bool,
    ) -> Result<HandleId, Error> {
        let entry = self.nodes.get(&node).ok_or(Error::NotFound)?;
        if readable && !Self::permitted(entry, credentials, 0o4) {
            return Err(Error::PermissionDenied);
        }
        if writable && !Self::permitted(entry, credentials, 0o2) {
            return Err(Error::PermissionDenied);
        }
        if writable && entry.metadata.kind == NodeKind::Directory {
            return Err(Error::IsDirectory);
        }
        let id = self.next_handle;
        self.next_handle = self
            .next_handle
            .checked_add(1)
            .ok_or(Error::HandleExhausted)?;
        self.handles.insert(
            id,
            OpenHandle {
                node,
                credentials,
                readable,
                writable,
            },
        );
        Ok(id)
    }

    pub fn read(
        &self,
        handle: HandleId,
        offset: usize,
        output: &mut [u8],
    ) -> Result<usize, Error> {
        let open = self.handles.get(&handle).ok_or(Error::InvalidHandle)?;
        if !open.readable {
            return Err(Error::PermissionDenied);
        }
        let node = self.nodes.get(&open.node).ok_or(Error::NotFound)?;
        if node.metadata.kind != NodeKind::File {
            return Err(Error::IsDirectory);
        }
        let Some(source) = node.data.get(offset..) else {
            return Ok(0);
        };
        let count = source.len().min(output.len());
        output[..count].copy_from_slice(&source[..count]);
        Ok(count)
    }

    pub fn write(
        &mut self,
        handle: HandleId,
        offset: usize,
        input: &[u8],
    ) -> Result<usize, Error> {
        let open = *self.handles.get(&handle).ok_or(Error::InvalidHandle)?;
        if !open.writable {
            return Err(Error::PermissionDenied);
        }
        let node = self.nodes.get_mut(&open.node).ok_or(Error::NotFound)?;
        if node.metadata.kind != NodeKind::File {
            return Err(Error::IsDirectory);
        }
        let end = offset
            .checked_add(input.len())
            .ok_or(Error::HandleExhausted)?;
        if end > node.data.len() {
            node.data.resize(end, 0);
        }
        node.data[offset..end].copy_from_slice(input);
        Ok(input.len())
    }

    pub fn close(&mut self, handle: HandleId) -> Result<(), Error> {
        let open = self.handles.remove(&handle).ok_or(Error::InvalidHandle)?;
        // POSIX-like lifetime: an unlinked file remains alive while any handle references it.
        let still_open = self.handles.values().any(|entry| entry.node == open.node);
        let unlinked = self
            .nodes
            .get(&open.node)
            .is_some_and(|node| node.metadata.links == 0);
        if unlinked && !still_open {
            self.nodes.remove(&open.node);
        }
        Ok(())
    }

    pub fn unlink(
        &mut self,
        parent: NodeId,
        name: &str,
        credentials: Credentials,
    ) -> Result<(), Error> {
        let dir = self.nodes.get(&parent).ok_or(Error::NotFound)?;
        if dir.metadata.kind != NodeKind::Directory {
            return Err(Error::NotDirectory);
        }
        if !Self::permitted(dir, credentials, 0o3) {
            return Err(Error::PermissionDenied);
        }
        let id = *dir.children.get(name).ok_or(Error::NotFound)?;
        let target = self.nodes.get(&id).ok_or(Error::NotFound)?;
        if target.metadata.kind == NodeKind::Directory && !target.children.is_empty() {
            return Err(Error::NotEmpty);
        }
        if target.metadata.kind == NodeKind::Directory
            && self.handles.values().any(|handle| handle.node == id)
        {
            return Err(Error::PermissionDenied);
        }
        self.nodes
            .get_mut(&parent)
            .ok_or(Error::NotFound)?
            .children
            .remove(name);
        if self.handles.values().any(|handle| handle.node == id) {
            self.nodes
                .get_mut(&id)
                .ok_or(Error::NotFound)?
                .metadata
                .links = 0;
        } else {
            self.nodes.remove(&id);
        }
        Ok(())
    }

    /// Rename within one directory for the initial contract slice.
    pub fn rename(
        &mut self,
        parent: NodeId,
        old: &str,
        new: &str,
        credentials: Credentials,
    ) -> Result<(), Error> {
        if !Self::valid_name(new) {
            return Err(Error::InvalidName);
        }
        let dir = self.nodes.get(&parent).ok_or(Error::NotFound)?;
        if dir.metadata.kind != NodeKind::Directory {
            return Err(Error::NotDirectory);
        }
        if !Self::permitted(dir, credentials, 0o3) {
            return Err(Error::PermissionDenied);
        }
        if dir.children.contains_key(new) {
            return Err(Error::AlreadyExists);
        }
        let id = *dir.children.get(old).ok_or(Error::NotFound)?;
        let dir = self.nodes.get_mut(&parent).ok_or(Error::NotFound)?;
        dir.children.remove(old);
        dir.children.insert(new.to_owned(), id);
        self.nodes.get_mut(&id).ok_or(Error::NotFound)?;
        Ok(())
    }

    pub fn handle_count(&self) -> usize {
        self.handles.len()
    }

    pub fn credentials_for_handle(&self, handle: HandleId) -> Result<Credentials, Error> {
        Ok(self
            .handles
            .get(&handle)
            .ok_or(Error::InvalidHandle)?
            .credentials)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROOT: Credentials = Credentials { uid: 0, gid: 0 };
    const BOB: Credentials = Credentials {
        uid: 1001,
        gid: 1001,
    };

    #[test]
    fn create_open_write_read_and_close() {
        let mut fs = MemFs::new();
        let file = fs
            .create_file(1, "hello", ROOT, Permissions::new(0o6, 0, 0))
            .unwrap();
        let handle = fs.open(file, ROOT, true, true).unwrap();
        assert_eq!(fs.write(handle, 0, b"affs").unwrap(), 4);
        let mut bytes = [0; 8];
        assert_eq!(fs.read(handle, 0, &mut bytes).unwrap(), 4);
        assert_eq!(&bytes[..4], b"affs");
        fs.close(handle).unwrap();
        assert_eq!(
            fs.read(handle, 0, &mut bytes),
            Err(Error::InvalidHandle)
        );
    }

    #[test]
    fn permissions_are_checked_at_open_and_directory_mutation() {
        let mut fs = MemFs::new();
        let dir = fs
            .create_dir(1, "private", ROOT, Permissions::new(0o7, 0, 0))
            .unwrap();
        assert_eq!(
            fs.create_file(dir, "denied", BOB, Permissions::new(0o6, 0, 0)),
            Err(Error::PermissionDenied)
        );
        let file = fs
            .create_file(1, "secret", ROOT, Permissions::new(0o6, 0, 0))
            .unwrap();
        assert_eq!(
            fs.open(file, BOB, true, false),
            Err(Error::PermissionDenied)
        );
    }

    #[test]
    fn open_unlinked_file_survives_until_last_handle_closes() {
        let mut fs = MemFs::new();
        let file = fs
            .create_file(1, "held", ROOT, Permissions::new(0o6, 0, 0))
            .unwrap();
        let handle = fs.open(file, ROOT, true, true).unwrap();
        fs.unlink(1, "held", ROOT).unwrap();
        assert_eq!(fs.metadata(file).unwrap().links, 0);
        assert_eq!(fs.write(handle, 0, b"still-open").unwrap(), 10);
        fs.close(handle).unwrap();
        assert_eq!(fs.metadata(file), Err(Error::NotFound));
    }

    #[test]
    fn rename_and_directory_nonempty_rules() {
        let mut fs = MemFs::new();
        let dir = fs
            .create_dir(1, "d", ROOT, Permissions::new(0o7, 0o7, 0o7))
            .unwrap();
        fs.create_file(dir, "a", ROOT, Permissions::new(0o6, 0, 0))
            .unwrap();
        assert_eq!(fs.unlink(1, "d", ROOT), Err(Error::NotEmpty));
        fs.rename(dir, "a", "b", ROOT).unwrap();
        assert!(fs.lookup(dir, "b", ROOT).is_ok());
    }

    #[test]
    fn stale_and_duplicate_close_handles_fail_closed() {
        let mut fs = MemFs::new();
        let file = fs
            .create_file(1, "x", ROOT, Permissions::new(0o6, 0, 0))
            .unwrap();
        let handle = fs.open(file, ROOT, true, false).unwrap();
        fs.close(handle).unwrap();
        assert_eq!(fs.close(handle), Err(Error::InvalidHandle));
        assert_eq!(fs.handle_count(), 0);
    }
}
