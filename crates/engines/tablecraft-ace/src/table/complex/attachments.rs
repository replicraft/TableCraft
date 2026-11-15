mod declaration;
pub use declaration::AttachmentMemberDeclaration;
mod discovery;
pub use discovery::{inspect_attachment_declarations, inspect_attachment_members};
mod metadata;
mod metadata_only;
#[cfg(all(feature = "journal", feature = "ace16-create"))]
pub(in crate::table) mod protection;
pub use metadata_only::{
    AttachmentMetadataColumn, read_attachment_metadata, read_attachment_metadata_with_limits,
};
mod read;
mod reader;
mod record;
pub use reader::{AttachmentReader, ParentAttachments};
pub(in crate::table::complex) mod schema;
pub use metadata::{AttachmentColumn, StoredAttachment};
pub use read::{read_attachment_column, read_attachment_column_with_limits};

pub(in crate::table::complex) use read::read_links;
