//! SQL-owner formatting retains dynamic wildcard identity and exact parse-back.
use crate::saved::{context::Context, render};
use std::fmt::{self, Display, Write};
use tablecraft_sql::select::{Name, Projection};

struct Wildcard<'a>(Option<&'a Name>);

impl Display for Wildcard<'_> {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(qualifier) = self.0 {
            write!(output, "{qualifier}.")?;
        }
        output.write_char('*')
    }
}

pub(in crate::saved) fn projection_body(
    value: &Projection,
    context: &mut Context<'_>,
) -> Result<String, render::Error> {
    match value {
        Projection::Wildcard(qualifier) => {
            let text = render::text(&Wildcard(qualifier.as_ref()), context)?;
            if context.projection(&text)? != *value {
                return Err(render::Error::Roundtrip);
            }
            Ok(text)
        }
        _ => render::projection(value, context),
    }
}
