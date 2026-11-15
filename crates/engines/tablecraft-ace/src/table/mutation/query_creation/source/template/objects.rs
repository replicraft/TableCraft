//! Positive default ACCDB role identity, independently of physical placement.
use crate::{
    InspectError, NativeImage, NativeObjectOrigin, NativeTableStorage, QueryCreationError,
    header::check,
};
use tablecraft_core::limits::{Resource, ResourceBudget};

#[derive(Clone, Copy)]
enum Parent {
    Root,
    Tables,
    Databases,
}

struct Spec {
    name: &'static str,
    kind: i16,
    flags: u32,
    parent: Parent,
    owner: Option<&'static [u8]>,
}

/// Fixed role metadata used to qualify its corresponding catalog row.
#[derive(Clone, Copy)]
pub(super) struct RoleFacts {
    pub(super) role: &'static str,
    pub(super) owner: Option<&'static [u8]>,
}

const SPECS: &[Spec] = &[
    Spec {
        name: "Tables",
        kind: 3,
        flags: 0x80000000,
        parent: Parent::Root,
        owner: Some(&[0x42, 0x59]),
    },
    Spec {
        name: "Databases",
        kind: 3,
        flags: 0x80000000,
        parent: Parent::Root,
        owner: Some(&[0x42, 0x59]),
    },
    Spec {
        name: "Relationships",
        kind: 3,
        flags: 0x80000000,
        parent: Parent::Root,
        owner: Some(&[0x42, 0x59]),
    },
    Spec {
        name: "MSysDb",
        kind: 2,
        flags: 0x80000000,
        parent: Parent::Databases,
        owner: Some(&[0x43, 0x5b]),
    },
    Spec {
        name: "MSysObjects",
        kind: 1,
        flags: 0x80000000,
        parent: Parent::Tables,
        owner: Some(&[0x42, 0x59]),
    },
    Spec {
        name: "MSysACEs",
        kind: 1,
        flags: 0x80000000,
        parent: Parent::Tables,
        owner: Some(&[0x42, 0x59]),
    },
    Spec {
        name: "MSysQueries",
        kind: 1,
        flags: 0x80000000,
        parent: Parent::Tables,
        owner: Some(&[0x42, 0x59]),
    },
    Spec {
        name: "MSysRelationships",
        kind: 1,
        flags: 0x80000000,
        parent: Parent::Tables,
        owner: Some(&[0x42, 0x59]),
    },
    Spec {
        name: "MSysComplexColumns",
        kind: 1,
        flags: 0x80000000,
        parent: Parent::Tables,
        owner: None,
    },
    Spec {
        name: "MSysComplexType_UnsignedByte",
        kind: 1,
        flags: 0x80030000,
        parent: Parent::Tables,
        owner: None,
    },
    Spec {
        name: "MSysComplexType_Short",
        kind: 1,
        flags: 0x80030000,
        parent: Parent::Tables,
        owner: None,
    },
    Spec {
        name: "MSysComplexType_Long",
        kind: 1,
        flags: 0x80030000,
        parent: Parent::Tables,
        owner: None,
    },
    Spec {
        name: "MSysComplexType_IEEESingle",
        kind: 1,
        flags: 0x80030000,
        parent: Parent::Tables,
        owner: None,
    },
    Spec {
        name: "MSysComplexType_IEEEDouble",
        kind: 1,
        flags: 0x80030000,
        parent: Parent::Tables,
        owner: None,
    },
    Spec {
        name: "MSysComplexType_GUID",
        kind: 1,
        flags: 0x80030000,
        parent: Parent::Tables,
        owner: None,
    },
    Spec {
        name: "MSysComplexType_Decimal",
        kind: 1,
        flags: 0x80030000,
        parent: Parent::Tables,
        owner: None,
    },
    Spec {
        name: "MSysComplexType_Text",
        kind: 1,
        flags: 0x80030000,
        parent: Parent::Tables,
        owner: None,
    },
    Spec {
        name: "MSysComplexType_Attachment",
        kind: 1,
        flags: 0x80030000,
        parent: Parent::Tables,
        owner: None,
    },
    Spec {
        name: "DataAccessPages",
        kind: 3,
        flags: 0x00000000,
        parent: Parent::Root,
        owner: Some(&[0x43, 0x5b]),
    },
    Spec {
        name: "Forms",
        kind: 3,
        flags: 0x00000000,
        parent: Parent::Root,
        owner: Some(&[0x43, 0x5b]),
    },
    Spec {
        name: "Modules",
        kind: 3,
        flags: 0x00000000,
        parent: Parent::Root,
        owner: Some(&[0x43, 0x5b]),
    },
    Spec {
        name: "Reports",
        kind: 3,
        flags: 0x00000000,
        parent: Parent::Root,
        owner: Some(&[0x43, 0x5b]),
    },
    Spec {
        name: "Scripts",
        kind: 3,
        flags: 0x00000000,
        parent: Parent::Root,
        owner: Some(&[0x43, 0x5b]),
    },
    Spec {
        name: "SysRel",
        kind: 3,
        flags: 0x00000000,
        parent: Parent::Root,
        owner: Some(&[0x43, 0x5b]),
    },
    Spec {
        name: "AccessLayout",
        kind: -32757,
        flags: 0x00000000,
        parent: Parent::Databases,
        owner: Some(&[0x43, 0x5b]),
    },
    Spec {
        name: "SummaryInfo",
        kind: -32757,
        flags: 0x00000000,
        parent: Parent::Databases,
        owner: Some(&[0x43, 0x5b]),
    },
    Spec {
        name: "UserDefined",
        kind: -32757,
        flags: 0x00000000,
        parent: Parent::Databases,
        owner: Some(&[0x43, 0x5b]),
    },
    Spec {
        name: "SharedStorage",
        kind: 1,
        flags: 0x800a0000,
        parent: Parent::Tables,
        owner: Some(&[0x43, 0x5b]),
    },
    Spec {
        name: "MSysAccessStorage",
        kind: 1,
        flags: 0x0000000a,
        parent: Parent::Tables,
        owner: Some(&[0x43, 0x5b]),
    },
    Spec {
        name: "MSysNavPaneGroupCategories",
        kind: 1,
        flags: 0x0000000a,
        parent: Parent::Tables,
        owner: Some(&[0x43, 0x5b]),
    },
    Spec {
        name: "MSysNavPaneGroups",
        kind: 1,
        flags: 0x0000000a,
        parent: Parent::Tables,
        owner: Some(&[0x43, 0x5b]),
    },
    Spec {
        name: "MSysNavPaneGroupToObjects",
        kind: 1,
        flags: 0x0000000a,
        parent: Parent::Tables,
        owner: Some(&[0x43, 0x5b]),
    },
    Spec {
        name: "MSysNavPaneObjectIDs",
        kind: 1,
        flags: 0x0000000a,
        parent: Parent::Tables,
        owner: Some(&[0x43, 0x5b]),
    },
    Spec {
        name: "MSysResources",
        kind: 1,
        flags: 0x0004000a,
        parent: Parent::Tables,
        owner: Some(&[0x43, 0x5b]),
    },
];
const TABLES: usize = 0;
const DATABASES: usize = 1;

pub(super) struct Objects<'image> {
    image: &'image NativeImage,
    roles: Vec<&'image NativeObjectOrigin>,
}

impl<'image> Objects<'image> {
    pub(super) fn capture(
        image: &'image NativeImage,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Self, QueryCreationError> {
        check(budget, cancelled)?;
        let origins = image.catalog().origins();
        let objects = image.catalog().catalog().objects();
        if origins.len() != objects.len() {
            return Err(QueryCreationError::Source);
        }
        let mut selected: [Option<&NativeObjectOrigin>; SPECS.len()] = [None; SPECS.len()];
        for (object, origin) in objects.iter().zip(origins) {
            check(budget, cancelled)?;
            if origin.type_code() == 5 && origin.flags() == 0 {
                // Query names belong to Tables, not the Databases metadata
                // namespace. A user query named MSysDb cannot claim that role.
                continue;
            }
            let name = object.name().as_str();
            budget.charge(
                Resource::Steps,
                name.len()
                    .checked_mul(SPECS.len())
                    .ok_or(QueryCreationError::Source)? as u64,
            )?;
            let position = SPECS
                .iter()
                .position(|spec| {
                    spec.name == name || (spec.name == "SharedStorage" && storage_name(name))
                })
                .ok_or(QueryCreationError::Source)?;
            let spec = &SPECS[position];
            if origin.type_code() != spec.kind
                || origin.flags() != spec.flags
                || (spec.kind == 1 && origin.table_storage() != Some(NativeTableStorage::Local))
                || selected[position].replace(origin).is_some()
            {
                return Err(QueryCreationError::Source);
            }
        }
        let tables = selected[TABLES].ok_or(QueryCreationError::Source)?;
        let databases = selected[DATABASES].ok_or(QueryCreationError::Source)?;
        let root = tables.parent_id();
        if root == 0 || origins.iter().any(|origin| origin.native_id() == root) {
            return Err(QueryCreationError::Source);
        }
        budget.charge(Resource::Steps, origins.len() as u64)?;
        budget.charge_allocation(SPECS.len() as u64, size_of::<&NativeObjectOrigin>() as u64)?;
        let mut roles = Vec::new();
        roles
            .try_reserve_exact(SPECS.len())
            .map_err(|_| InspectError::Allocation)?;
        for (spec, origin) in SPECS.iter().zip(selected) {
            check(budget, cancelled)?;
            let origin = origin.ok_or(QueryCreationError::Source)?;
            let parent = match spec.parent {
                Parent::Root => root,
                Parent::Tables => tables.native_id(),
                Parent::Databases => databases.native_id(),
            };
            if origin.parent_id() != parent {
                return Err(QueryCreationError::Source);
            }
            roles.push(origin);
        }
        for origin in origins {
            check(budget, cancelled)?;
            if origin.type_code() == 5
                && (origin.flags() != 0 || origin.parent_id() != tables.native_id())
            {
                return Err(QueryCreationError::Source);
            }
        }
        Ok(Self { image, roles })
    }

    pub(super) fn native_id(
        &self,
        name: &str,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Option<i32>, QueryCreationError> {
        for (position, spec) in SPECS.iter().enumerate() {
            check(budget, cancelled)?;
            budget.charge(Resource::Steps, spec.name.len().max(name.len()) as u64)?;
            if spec.name == name {
                return Ok(Some(self.roles[position].native_id()));
            }
        }
        Ok(None)
    }

    pub(super) fn parent(&self) -> i32 {
        self.roles[TABLES].native_id()
    }

    pub(super) fn facts(
        &self,
        id: i32,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Option<RoleFacts>, QueryCreationError> {
        for (position, origin) in self.roles.iter().enumerate() {
            check(budget, cancelled)?;
            budget.charge(Resource::Steps, 1)?;
            if origin.native_id() == id {
                let spec = &SPECS[position];
                return Ok(Some(RoleFacts {
                    role: spec.name,
                    owner: spec.owner,
                }));
            }
        }
        Ok(None)
    }

    pub(super) fn image(&self) -> &'image NativeImage {
        self.image
    }
}

fn storage_name(name: &str) -> bool {
    let Some(value) = name
        .strip_prefix("f_")
        .and_then(|value| value.strip_suffix("_Data"))
    else {
        return false;
    };
    value.len() == 32 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}
