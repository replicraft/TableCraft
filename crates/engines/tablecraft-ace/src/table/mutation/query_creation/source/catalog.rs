//! Complete QueryDef append cohort, with protected ordinary local tables.
use super::Cohort;
use crate::{
    NativeImage, NativeTableStorage, QueryCreationError, TableSchema,
    header::check,
    properties::database as database_properties,
    queries::creation::kind::QueryFamily,
    read_table,
    table::{catalog_protection, mutation::catalog_property::ledger},
};
use tablecraft_core::{
    limits::{Resource, ResourceBudget},
    values::Value,
};

const SYSTEM_FLAGS: u32 = 0x8000_0002;
const LOCAL_TABLE_TYPE: i16 = 1;
const CONTAINER_TYPE: i16 = 3;
const QUERY_TYPE: i16 = 5;
const SYSTEM_ROLES: [(&str, i16); 8] = [
    ("DatabaseRoot", CONTAINER_TYPE),
    ("Tables", CONTAINER_TYPE),
    ("Databases", CONTAINER_TYPE),
    ("Relationships", CONTAINER_TYPE),
    ("MSysObjects", LOCAL_TABLE_TYPE),
    ("MSysRelationships", LOCAL_TABLE_TYPE),
    ("MSysACEs", LOCAL_TABLE_TYPE),
    ("MSysQueries", LOCAL_TABLE_TYPE),
];

pub(super) fn qualify(
    image: &NativeImage,
    schema: &TableSchema,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<i32, QueryCreationError> {
    qualify_roles(
        image,
        schema,
        QueryStorage::Existing,
        Cohort::Family(QueryFamily::Select),
        budget,
        cancelled,
    )
}

pub(super) fn qualify_missing(
    image: &NativeImage,
    schema: &TableSchema,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<i32, QueryCreationError> {
    qualify_roles(
        image,
        schema,
        QueryStorage::Missing,
        Cohort::Family(QueryFamily::Select),
        budget,
        cancelled,
    )
}

pub(super) fn qualify_update(
    image: &NativeImage,
    schema: &TableSchema,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<i32, QueryCreationError> {
    qualify_roles(
        image,
        schema,
        QueryStorage::Existing,
        Cohort::Family(QueryFamily::Update),
        budget,
        cancelled,
    )
}

pub(super) fn qualify_delete(
    image: &NativeImage,
    schema: &TableSchema,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<i32, QueryCreationError> {
    qualify_roles(
        image,
        schema,
        QueryStorage::Existing,
        Cohort::Family(QueryFamily::Delete),
        budget,
        cancelled,
    )
}

pub(super) fn qualify_cohort(
    image: &NativeImage,
    schema: &TableSchema,
    cohort: Cohort,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<i32, QueryCreationError> {
    match cohort {
        Cohort::Family(QueryFamily::Select) => qualify(image, schema, budget, cancelled),
        Cohort::Family(QueryFamily::Update) => qualify_update(image, schema, budget, cancelled),
        Cohort::Family(QueryFamily::Delete) => qualify_delete(image, schema, budget, cancelled),
        Cohort::PreservedDefinitions => qualify_roles(
            image,
            schema,
            QueryStorage::Existing,
            cohort,
            budget,
            cancelled,
        ),
    }
}

#[derive(Clone, Copy)]
enum QueryStorage {
    Existing,
    Missing,
}

fn qualify_roles(
    image: &NativeImage,
    schema: &TableSchema,
    queries: QueryStorage,
    cohort: Cohort,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<i32, QueryCreationError> {
    let roles = match queries {
        QueryStorage::Existing => &SYSTEM_ROLES[..],
        QueryStorage::Missing => &SYSTEM_ROLES[..SYSTEM_ROLES.len() - 1],
    };
    let objects = image.catalog().catalog().objects();
    let origins = image.catalog().origins();
    if objects.len() != origins.len()
        || usize::try_from(schema.declared_rows()).ok() != Some(objects.len())
    {
        return Err(QueryCreationError::Source);
    }
    let role = |name: &str| {
        objects
            .iter()
            .position(|object| object.name().as_str() == name)
            .and_then(|position| origins.get(position))
            .ok_or(QueryCreationError::Source)
    };
    let names = objects.iter().try_fold(0_usize, |total, object| {
        check(budget, cancelled)?;
        total
            .checked_add(object.name().as_str().len())
            .ok_or(QueryCreationError::Source)
    })?;
    // Base roles and the three selected containers traverse the catalog names;
    // the database role owner separately charges its own containment lookup.
    let role_work = names
        .checked_mul(roles.len() + 3)
        .ok_or(QueryCreationError::Source)?;
    budget.charge(Resource::Steps, role_work as u64)?;
    let root = role("DatabaseRoot")?;
    let tables = role("Tables")?;
    let databases = role("Databases")?;
    for &(name, kind) in roles {
        check(budget, cancelled)?;
        let origin = role(name)?;
        let parent = if name == "DatabaseRoot" {
            0
        } else if kind == CONTAINER_TYPE {
            root.native_id()
        } else {
            tables.native_id()
        };
        if origin.type_code() != kind
            || origin.parent_id() != parent
            || !origin.is_system()
            || origin.flags() & !SYSTEM_FLAGS != 0
            || (kind == LOCAL_TABLE_TYPE
                && origin.table_storage() != Some(NativeTableStorage::Local))
        {
            return Err(QueryCreationError::Source);
        }
    }
    let database = database_properties::role(image.catalog(), budget, cancelled)?;
    if database.is_some_and(|origin| {
        !origin.is_system()
            || origin.type_code() != 2
            || origin.parent_id() != databases.native_id()
            || origin.flags() & !SYSTEM_FLAGS != 0
    }) {
        return Err(QueryCreationError::Source);
    }
    for (object, origin) in objects.iter().zip(origins) {
        check(budget, cancelled)?;
        budget.charge(
            Resource::Steps,
            (object.name().as_str().len() * roles.len()) as u64,
        )?;
        if origin.is_system() {
            if !roles
                .iter()
                .any(|(name, _)| *name == object.name().as_str())
                && database.is_none_or(|database| database.object_id() != origin.object_id())
            {
                return Err(QueryCreationError::Source);
            }
        } else {
            let ordinary = origin.type_code() == LOCAL_TABLE_TYPE
                && origin.table_storage() == Some(NativeTableStorage::Local);
            if (matches!(queries, QueryStorage::Missing) && !ordinary)
                || (!ordinary && origin.type_code() != QUERY_TYPE)
                || (ordinary && origin.flags() != 0)
                || (!ordinary && !cohort.protects(origin.flags()))
                || origin.parent_id() != tables.native_id()
            {
                return Err(QueryCreationError::Source);
            }
        }
        catalog_protection::require_object(image, object, budget, cancelled)
            .map_err(super::edit_error)?;
    }
    catalog_protection::require_database_properties(image, database, budget, cancelled)
        .map_err(super::edit_error)?;
    // The existing ledger binds all real LvProp descriptors, MR2 bytes and LVAL
    // owners. It grants no data-write/default/constraint or program authority.
    drop(
        ledger::capture_retained(image.as_bytes(), image.catalog(), budget, cancelled)
            .map_err(super::edit_error)?,
    );

    let snapshot = read_table(
        &mut image.reader(),
        image.catalog().catalog().scope(),
        schema.name(),
        budget,
        cancelled,
    )?;
    if snapshot.rows().len() != origins.len() {
        return Err(QueryCreationError::Source);
    }
    budget.charge(Resource::Steps, schema.columns().len() as u64)?;
    let id = schema
        .columns()
        .iter()
        .position(|column| column.name() == "Id")
        .ok_or(QueryCreationError::Source)?;
    for row in snapshot.rows() {
        check(budget, cancelled)?;
        if row.len() != schema.columns().len() {
            return Err(QueryCreationError::Source);
        }
        let Some(Value::Int32(id)) = row.get(id) else {
            return Err(QueryCreationError::Source);
        };
        budget.charge(Resource::Steps, origins.len() as u64)?;
        let origin = origins
            .iter()
            .find(|origin| origin.native_id() == *id)
            .ok_or(QueryCreationError::Source)?;
        let properties = !origin.is_system() && origin.type_code() == LOCAL_TABLE_TYPE
            || database.is_some_and(|database| database.object_id() == origin.object_id());
        for (column, value) in schema.columns().iter().zip(row) {
            check(budget, cancelled)?;
            // Only the separately checked property owner may retain LvProp.
            // Query/module/body/foreign payloads never become inert by omission.
            let protected_property = properties && column.name() == "LvProp";
            if !column.fixed()
                && column.name() != "Name"
                && !protected_property
                && *value != Value::Null
            {
                return Err(QueryCreationError::Source);
            }
        }
    }
    Ok(tables.native_id())
}
