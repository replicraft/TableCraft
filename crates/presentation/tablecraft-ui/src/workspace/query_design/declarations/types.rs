//! Evidenced Query Parameters choices; these are SQL owner inputs, not native tags.
pub(super) const CHOICES: [(&str, &str); 15] = [
    ("qbe-parameter-boolean", "YESNO"),
    ("qbe-parameter-byte", "BYTE"),
    ("qbe-parameter-integer", "SHORT"),
    ("qbe-parameter-long", "LONG"),
    ("qbe-parameter-currency", "CURRENCY"),
    ("qbe-parameter-single", "SINGLE"),
    ("qbe-parameter-double", "DOUBLE"),
    ("qbe-parameter-date", "DATETIME"),
    ("qbe-parameter-binary", "BINARY"),
    ("qbe-parameter-text", "TEXT"),
    ("qbe-parameter-ole", "LONGBINARY"),
    ("qbe-parameter-long-text", "LONGTEXT"),
    ("qbe-parameter-guid", "GUID"),
    ("qbe-parameter-decimal", "DECIMAL"),
    ("qbe-parameter-value", "VALUE"),
];
