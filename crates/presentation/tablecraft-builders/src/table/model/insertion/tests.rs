use super::*;

#[test]
fn insertion_preserves_manual_key_description_identity_and_snapshot_order() {
    let mut draft = TableDraft::design();
    let first = draft
        .add_named_field(DraftFieldType::Number, "First")
        .unwrap();
    let last = draft
        .add_named_field(DraftFieldType::ShortText, "Last")
        .unwrap();
    draft.set_primary_key(Some(first)).unwrap();
    draft
        .set_field_description(last, Some("Kept description"))
        .unwrap();
    let before = draft.revision();
    let inserted = draft
        .insert_named_field_before(first, DraftFieldType::Currency, "Middle")
        .unwrap();
    assert_eq!(draft.revision(), before + 1);
    let fields = draft.fields();
    assert_eq!(
        fields.iter().map(|field| field.id()).collect::<Vec<_>>(),
        [inserted, first, last]
    );
    assert_eq!(fields[1].name(), "First");
    assert!(fields[1].is_primary());
    assert_eq!(fields[2].description(), Some("Kept description"));
    let snapshot = draft.snapshot("Authored").unwrap();
    assert_eq!(
        snapshot
            .fields()
            .iter()
            .map(|field| field.name())
            .collect::<Vec<_>>(),
        ["Middle", "First", "Last"]
    );
    assert!(snapshot.fields()[1].is_primary());
}

#[test]
fn invalid_insertion_and_generated_id_displacement_leave_exact_declarations_unchanged() {
    let mut draft = TableDraft::initial();
    let id = draft.fields()[0].id();
    let ordinary = draft
        .add_named_field(DraftFieldType::Number, "Count")
        .unwrap();
    let before = draft.snapshot("Original").unwrap();
    assert_eq!(
        draft.insert_named_field_before(id, DraftFieldType::ShortText, "BeforeID"),
        Err(TableDraftError::ProtectedField)
    );
    assert_eq!(
        draft.insert_named_field_before(ordinary, DraftFieldType::Number, "Count"),
        Err(TableDraftError::InvalidName)
    );
    assert_eq!(
        draft.insert_named_field_before(ordinary, DraftFieldType::AutoNumberIncrement, "OtherID"),
        Err(TableDraftError::ProtectedField)
    );
    assert!(draft.snapshot("Original").unwrap() == before);
    let middle = draft
        .insert_named_field_before(ordinary, DraftFieldType::ShortText, "Middle")
        .unwrap();
    assert_eq!(
        draft
            .fields()
            .iter()
            .map(|field| field.id())
            .collect::<Vec<_>>(),
        [id, middle, ordinary]
    );
}

#[test]
fn inserted_field_limit_and_removed_anchor_refuse_without_identity_reuse_or_revision_change() {
    let mut draft = TableDraft::initial();
    let first = draft
        .add_named_field(DraftFieldType::Number, "First")
        .unwrap();
    let removed = draft
        .add_named_field(DraftFieldType::ShortText, "Removed")
        .unwrap();
    draft.remove_field(removed).unwrap();
    let revision = draft.revision();
    assert_eq!(
        draft.insert_named_field_before(removed, DraftFieldType::Number, "NoTarget"),
        Err(TableDraftError::MissingField)
    );
    assert_eq!(draft.revision(), revision);
    for index in 2..255 {
        draft
            .add_named_field(DraftFieldType::Number, &format!("Field{index}"))
            .unwrap();
    }
    assert_eq!(draft.fields().len(), 255);
    let before = draft.snapshot("AtLimit").unwrap();
    assert_eq!(
        draft.insert_named_field_before(first, DraftFieldType::Number, "TooMany"),
        Err(TableDraftError::Limit)
    );
    assert!(draft.snapshot("AtLimit").unwrap() == before);
}
