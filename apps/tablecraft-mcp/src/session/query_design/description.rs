//! Exact source selectors and metadata-only availability cross the MCP boundary.
use super::{Session, arg, metadata};
use serde_json::{Value, json};
use tablecraft_runtime::{
    Command, QueryDesignSource, QueryDesignSourceAvailability, QueryDesignSourceUnavailable,
    QueryDesignTarget, Response,
};

impl Session {
    pub(super) fn describe_design_source(
        &mut self,
        args: &Value,
        revision: u64,
    ) -> Result<Value, String> {
        crate::requests::validate("describe_query_design", args)?;
        let source = if args.get("table").is_some() {
            QueryDesignSource::TableName(arg::owned(args, "table")?)
        } else {
            QueryDesignSource::SavedQuery(arg::saved(args, revision)?)
        };
        let response = self.request(Command::DescribeQueryDesign {
            target: QueryDesignTarget {
                document_revision: revision,
            },
            source,
        })?;
        let Response::QueryDesignSource {
            target,
            source,
            availability,
        } = response
        else {
            return Err("Unexpected query-design metadata response".into());
        };
        if target.document_revision != revision || !matches_selection(&source, args, revision)? {
            return Err("The query-design metadata belongs to another source or revision".into());
        }

        let mut result = json!({"document_revision": revision});
        result["source"] = source_json(source);
        match availability {
            QueryDesignSourceAvailability::Available(table) => {
                result["available"] = Value::Bool(true);
                result["metadata"] = metadata(&table);
            }
            QueryDesignSourceAvailability::Unavailable(reason) => {
                result["available"] = Value::Bool(false);
                result["reason"] = Value::from(reason_code(reason));
            }
        }
        Ok(result)
    }
}

fn matches_selection(
    source: &QueryDesignSource,
    args: &Value,
    revision: u64,
) -> Result<bool, String> {
    match source {
        QueryDesignSource::TableName(name) => {
            Ok(args.get("table").is_some() && name == arg::text(args, "table")?)
        }
        QueryDesignSource::SavedQuery(query) => {
            if args.get("table").is_some() {
                return Ok(false);
            }
            let object_id = arg::text(args, "object_id")?
                .parse::<u128>()
                .map_err(|error| error.to_string())?;
            Ok(query.document_revision == revision
                && query.object_id == object_id
                && query.name == arg::text(args, "name")?)
        }
    }
}

fn source_json(source: QueryDesignSource) -> Value {
    match source {
        QueryDesignSource::TableName(table) => json!({
            "kind": "table",
            "table": table,
        }),
        QueryDesignSource::SavedQuery(query) => json!({
            "kind": "saved_query",
            "object_id": query.object_id.to_string(),
            "name": query.name,
        }),
    }
}

fn reason_code(reason: QueryDesignSourceUnavailable) -> &'static str {
    match reason {
        QueryDesignSourceUnavailable::Unsupported => "unsupported",
        QueryDesignSourceUnavailable::Parameters => "parameters",
        QueryDesignSourceUnavailable::NeedsSchemaDiscovery => "needs_schema_discovery",
    }
}
