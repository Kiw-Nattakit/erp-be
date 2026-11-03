//! SeaORM entities for the HRM leave-management tables.
//!
//! Tables are created by migrations
//! `m20240101_000010_create_leave_tables`,
//! `m20240101_000011_create_notification_table` and
//! `m20240101_000012_create_approval_chain_table`.

use chrono::{DateTime, FixedOffset, NaiveDate, NaiveDateTime};
use sea_orm::entity::prelude::*;

/// `leave_types`
pub mod leave_types {
    use super::*;

    #[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
    #[sea_orm(table_name = "leave_types")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: Uuid,
        #[sea_orm(unique)]
        pub code: String,
        pub name: String,
        pub description: Option<String>,
        pub default_days: i32,
        pub is_paid: bool,
        pub is_active: bool,
        pub requires_approval: bool,
        pub min_days_notice: i32,
        pub max_consecutive_days: Option<i32>,
        pub carry_forward: bool,
        pub max_carry_forward_days: Option<i32>,
        pub approval_levels: i32,
        pub created_at: NaiveDateTime,
        pub updated_at: NaiveDateTime,
    }

    impl ActiveModelBehavior for ActiveModel {}

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}
}

/// `leave_balances`
pub mod leave_balances {
    use super::*;

    #[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
    #[sea_orm(table_name = "leave_balances")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: Uuid,
        pub employee_id: Uuid,
        pub leave_type_id: Uuid,
        pub year: i32,
        pub entitled_days: Decimal,
        pub used_days: Decimal,
        pub pending_days: Decimal,
        pub carried_forward_days: Decimal,
        pub version: i32,
        pub created_at: NaiveDateTime,
        pub updated_at: NaiveDateTime,
    }

    impl ActiveModelBehavior for ActiveModel {}

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}
}

/// `leave_requests`
pub mod leave_requests {
    use super::*;

    #[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
    #[sea_orm(table_name = "leave_requests")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: Uuid,
        pub employee_id: Uuid,
        pub leave_type_id: Uuid,
        pub start_date: NaiveDate,
        pub end_date: NaiveDate,
        pub total_days: Decimal,
        pub reason: Option<String>,
        pub status: String,
        pub rejection_reason: Option<String>,
        pub contact_phone: Option<String>,
        pub contact_email: Option<String>,
        pub assigned_person_id: Option<Uuid>,
        pub submitted_at: NaiveDateTime,
        pub processed_at: Option<NaiveDateTime>,
        pub processed_by: Option<Uuid>,
        pub version: i32,
        pub created_at: NaiveDateTime,
        pub updated_at: NaiveDateTime,
    }

    impl ActiveModelBehavior for ActiveModel {}

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}
}

/// `leave_approvals`
pub mod leave_approvals {
    use super::*;

    #[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
    #[sea_orm(table_name = "leave_approvals")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: Uuid,
        pub leave_request_id: Uuid,
        pub level: i32,
        pub approver_id: Uuid,
        pub status: String,
        pub decision_at: Option<NaiveDateTime>,
        pub comments: Option<String>,
        pub created_at: NaiveDateTime,
        pub updated_at: NaiveDateTime,
    }

    impl ActiveModelBehavior for ActiveModel {}

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}
}

/// `approval_chains`
pub mod approval_chains {
    use super::*;

    #[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
    #[sea_orm(table_name = "approval_chains")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: Uuid,
        pub employee_id: Uuid,
        pub leave_type_id: Uuid,
        pub level: i32,
        pub approver_id: Uuid,
        pub is_active: bool,
        pub effective_from: Option<NaiveDate>,
        pub effective_to: Option<NaiveDate>,
        pub reason: Option<String>,
        pub created_at: NaiveDateTime,
        pub updated_at: NaiveDateTime,
    }

    impl ActiveModelBehavior for ActiveModel {}

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}
}

/// `notifications`
///
/// Note: the notification kind is stored in a column named `type`, which is a
/// Rust keyword - hence `notification_type` mapped through `column_name`.
pub mod notifications {
    use super::*;

    #[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
    #[sea_orm(table_name = "notifications")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: Uuid,
        pub recipient_id: Uuid,
        pub sender_id: Option<Uuid>,
        #[sea_orm(column_name = "type")]
        pub notification_type: String,
        pub title: String,
        pub message: String,
        pub reference_type: Option<String>,
        pub reference_id: Option<Uuid>,
        pub is_read: bool,
        pub read_at: Option<DateTime<FixedOffset>>,
        pub delivery_method: String,
        pub is_delivered: bool,
        pub delivered_at: Option<DateTime<FixedOffset>>,
        pub created_at: DateTime<FixedOffset>,
    }

    impl ActiveModelBehavior for ActiveModel {}

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}
}
