//! Inert local SELECT designs use real builders and the existing naming widget.
use super::table_metadata;
use crate::workspace::preview::{Preview, fixtures};
use crate::{ObjectKind, ObjectTarget};
use tablecraft_builders::query::{
    DesignColumn, DesignExpression, DesignSource, QueryDesignDraft, build,
};

use tablecraft_sql::select::SelectPredicate;

impl Preview {
    pub(in crate::workspace::preview) fn prepare_local_select_design(
        &mut self,
        wildcard: bool,
        naming: bool,
    ) {
        self.mock_open_object(ObjectTarget {
            document_revision: fixtures::REVISION,
            kind: ObjectKind::Sql,
        });

        let columns = if wildcard {
            vec![DesignColumn {
                delete_role: Default::default(),
                update_to: String::new(),
                expression: DesignExpression::AllFields(Some(1)),
                total: Default::default(),
                alias: None,
                show: true,
                sort: None,
                criteria: Vec::new(),
            }]
        } else {
            let mut customer = DesignColumn::field(1, "CustomerName".into());
            customer.alias = Some("Name".into());
            vec![DesignColumn::field(1, "CustomerID".into()), customer]
        };
        let draft = QueryDesignDraft {
            delete_target_mode: Default::default(),
            delete_distinct_row: false,
            operation: Default::default(),
            predicate: SelectPredicate::All,
            totals: false,
            parameters: Vec::new(),
            sources: vec![DesignSource {
                id: 1,
                table: "Customers".into(),
                alias: None,
            }],
            joins: Vec::new(),
            columns,
        };
        let metadata = vec![table_metadata("Customers")];
        let built = build(&draft, &metadata).expect("authored direct-field/wildcard design");

        // NO_CLONE: The mutable SQL editor and the independently completed
        // builder reply both retain their spelling until checked import accepts
        // that reply; borrowing cannot survive replacement of the editor owner.
        assert!(self.state.replace_query_sql(built.sql.clone()));
        let request = self
            .state
            .query_design_request()
            .expect("synthetic local Design tab");
        let submitted = self
            .state
            .capture_query_draft()
            .expect("bounded synthetic local SQL");
        let id = self.request();
        assert!(self.state.begin_query_design_import(request, submitted, id));
        assert!(
            self.state
                .set_query_design_built(id, built, metadata)
                .is_some()
        );

        if naming {
            // Name entry is a real shared widget over synthetic authoring facts.
            // Do not submit it: the preview has no native review or save owner.
            assert!(self.state.begin_query_creation_name());
            assert!(
                self.state
                    .set_query_creation_name("Customer details".into())
            );
        }
    }
}
