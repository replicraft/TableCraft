//! Closed QueryDef requests move owned wire text into the existing Runtime.
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::Value;
use std::sync::Arc;
use tablecraft_runtime::{Command, QueryCreationTarget, SavedQueryTarget};

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct Source<'a> {
    object_id: &'a str,
    name: &'a str,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct Authored<'a> {
    document_revision: u64,
    draft_revision: u64,
    sql: &'a str,
    destination: &'a str,
    #[serde(borrow)]
    source: Option<Source<'a>>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct Stored<'a> {
    document_revision: u64,
    object_id: &'a str,
    name: &'a str,
    destination: &'a str,
}

pub(crate) fn validate(operation: &str, arguments: &Value) -> Result<(), String> {
    match operation {
        "review_query_creation" => Authored::deserialize(arguments).map(|_| ()),
        "review_stored_query_copy" => Stored::deserialize(arguments).map(|_| ()),
        _ => return Err("Unknown QueryDef review operation".into()),
    }
    .map_err(|error| error.to_string())
}

fn take_text(arguments: &mut Value, key: &str) -> Result<String, String> {
    match arguments.get_mut(key).map(Value::take) {
        Some(Value::String(text)) => Ok(text),
        _ => Err(format!("Expected string argument {key}")),
    }
}

/// The actor already validates the wire envelope; direct Session consumers use
/// the same borrowed validation here before any owned input is transferred.
pub(crate) fn command(
    operation: &str,
    mut arguments: Value,
    revision: u64,
) -> Result<Command, String> {
    match operation {
        "review_query_creation" => {
            let (draft_revision, source_id) = {
                let request =
                    Authored::deserialize(&arguments).map_err(|error| error.to_string())?;
                if request.document_revision != revision {
                    return Err("Stale QueryDef creation document revision".into());
                }
                let source = request
                    .source
                    .as_ref()
                    .map(|source| source.object_id.parse::<u128>())
                    .transpose()
                    .map_err(|error| error.to_string())?;
                (request.draft_revision, source)
            };
            let source = match source_id {
                Some(object_id) => {
                    let source = arguments
                        .get_mut("source")
                        .ok_or("Saved source is absent")?;
                    Some(SavedQueryTarget {
                        document_revision: revision,
                        object_id,
                        name: take_text(source, "name")?,
                    })
                }
                None => None,
            };
            let destination = take_text(&mut arguments, "destination")?;
            let sql = Arc::new(take_text(&mut arguments, "sql")?);
            Ok(Command::ReviewQueryCreation {
                target: QueryCreationTarget {
                    document_revision: revision,
                    draft_revision,
                    source,
                },
                sql,
                destination,
            })
        }
        "review_stored_query_copy" => {
            let object_id = {
                let request = Stored::deserialize(&arguments).map_err(|error| error.to_string())?;
                if request.document_revision != revision {
                    return Err("Stale stored-query copy document revision".into());
                }
                request
                    .object_id
                    .parse::<u128>()
                    .map_err(|error| error.to_string())?
            };
            let name = take_text(&mut arguments, "name")?;
            let destination = take_text(&mut arguments, "destination")?;
            Ok(Command::ReviewStoredQueryCopy {
                target: SavedQueryTarget {
                    document_revision: revision,
                    object_id,
                    name,
                },
                destination,
            })
        }
        _ => Err("Unknown QueryDef review operation".into()),
    }
}

#[cfg(test)]
mod tests;
