//! Exact binary original shape; byte capacity is not text length.
use super::Error;
use crate::{CreateColumn, format::data_type::SHORT_BINARY};

pub(super) struct Shape {
    pub(super) kind: u8,
    pub(super) width: u16,
    pub(super) precision: u8,
    pub(super) scale: u8,
}

impl Shape {
    pub(super) fn capture(column: CreateColumn<'_>) -> Result<Self, Error> {
        let shape = Self {
            kind: SHORT_BINARY,
            width: u16::try_from(column.max_binary_bytes().ok_or(Error::InvalidRecord)?)
                .map_err(|_| Error::InvalidRecord)?,
            precision: 0,
            scale: 0,
        };
        let _validated = shape.column(column.name())?;
        Ok(shape)
    }

    pub(super) fn column<'a>(&self, name: &'a str) -> Result<CreateColumn<'a>, Error> {
        if self.kind != SHORT_BINARY || self.precision != 0 || self.scale != 0 {
            return Err(Error::InvalidRecord);
        }
        CreateColumn::short_binary(name, usize::from(self.width)).map_err(Error::Declaration)
    }
}
