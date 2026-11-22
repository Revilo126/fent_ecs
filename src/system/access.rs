//! [`Access`]'s provide ways to ensure access to objects within used within a [`crate::system::System`] through a [`crate::world::unsafe_world_cell::UnsafeWorldCell`].
//!
//! It does so by recording every read and write to itself, when a conflit occurs it returns an
//! [`Err`] holding the resulted [`AccessError`].
//!
//! This [`Err`] can be used by the handler as it sees fit, such as being used to construct the
//! [`crate::schedule::Schedule`]'s stages.

use std::any::TypeId;

#[derive(Default, Clone)]
pub struct Access {
    reads: Vec<TypeId>,
    writes: Vec<TypeId>,
}

impl Access {
    pub fn read<T: 'static>(&mut self) -> Result<(), AccessError> {
        let id = TypeId::of::<T>();

        if self.writes.contains(&id) {
            return Err(AccessError::ReadWriteConflict);
        }

        self.reads.push(id);
        Ok(())
    }

    pub fn write<T: 'static>(&mut self) -> Result<(), AccessError> {
        let id = TypeId::of::<T>();

        if self.reads.contains(&id) || self.writes.contains(&id) {
            return Err(AccessError::WriteWriteConflict);
        }

        self.writes.push(id);
        Ok(())
    }
}

#[derive(Debug)]
pub enum AccessError {
    ReadWriteConflict,
    WriteWriteConflict,
}
