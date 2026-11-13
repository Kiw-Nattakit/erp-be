//! Purchase Domain Entities

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::DomainError;

/// Value object for Quantity
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Copy)]
pub struct Quantity(i64);

impl Quantity {
    pub fn new(value: i64) -> Result<Self, DomainError> {
        if value < 0 {
            return Err(DomainError::NegativeQuantity(value));
        }
        Ok(Self(value))
    }

    pub fn zero() -> Self {
        Self(0)
    }
    pub fn value(&self) -> i64 {
        self.0
    }
    pub fn is_zero(&self) -> bool {
        self.0 == 0
    }
}

impl std::ops::Add for Quantity {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output {
        Self(self.0 + rhs.0)
    }
}

impl std::ops::Sub for Quantity {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self::Output {
        Self(self.0 - rhs.0)
    }
}

/// PR Status enum
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PRStatus {
    Draft,
    Pending,
    Approved,
    Rejected,
    Cancelled,
}

impl PRStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            PRStatus::Draft => "DRAFT",
            PRStatus::Pending => "PENDING",
            PRStatus::Approved => "APPROVED",
            PRStatus::Rejected => "REJECTED",
            PRStatus::Cancelled => "CANCELLED",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s.to_uppercase().as_str() {
            "PENDING" => PRStatus::Pending,
            "APPROVED" => PRStatus::Approved,
            "REJECTED" => PRStatus::Rejected,
            "CANCELLED" => PRStatus::Cancelled,
            _ => PRStatus::Draft,
        }
    }
}

/// PO Status enum
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum POStatus {
    Draft,
    Confirmed,
    PartiallyReceived,
    Received,
    Cancelled,
}

impl POStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            POStatus::Draft => "DRAFT",
            POStatus::Confirmed => "CONFIRMED",
            POStatus::PartiallyReceived => "PARTIALLY_RECEIVED",
            POStatus::Received => "RECEIVED",
            POStatus::Cancelled => "CANCELLED",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s.to_uppercase().as_str() {
            "CONFIRMED" => POStatus::Confirmed,
            "PARTIALLY_RECEIVED" => POStatus::PartiallyReceived,
            "RECEIVED" => POStatus::Received,
            "CANCELLED" => POStatus::Cancelled,
            _ => POStatus::Draft,
        }
    }
}

/// GR Status enum
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GRStatus {
    Pending,
    Received,
    Inspected,
    Rejected,
}

impl GRStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            GRStatus::Pending => "PENDING",
            GRStatus::Received => "RECEIVED",
            GRStatus::Inspected => "INSPECTED",
            GRStatus::Rejected => "REJECTED",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s.to_uppercase().as_str() {
            "PENDING" => GRStatus::Pending,
            "INSPECTED" => GRStatus::Inspected,
            "REJECTED" => GRStatus::Rejected,
            _ => GRStatus::Received,
        }
    }
}

/// Purchase Requisition Line Item
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PRLineItem {
    pub id: Uuid,
    pub sku_id: Uuid,
    pub warehouse_id: Uuid,
    pub requested_quantity: Quantity,
    pub unit: String,
    pub notes: Option<String>,
}

impl PRLineItem {
    pub fn new(
        sku_id: Uuid,
        warehouse_id: Uuid,
        requested_quantity: Quantity,
        unit: String,
        notes: Option<String>,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            sku_id,
            warehouse_id,
            requested_quantity,
            unit,
            notes,
        }
    }
}

/// Purchase Requisition Aggregate
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PurchaseRequisition {
    pub id: Uuid,
    pub pr_number: String,
    pub requester_id: String,
    pub requester_name: String,
    pub department: Option<String>,
    pub status: PRStatus,
    pub line_items: Vec<PRLineItem>,
    pub requested_at: DateTime<Utc>,
    pub approved_at: Option<DateTime<Utc>>,
    pub approved_by: Option<String>,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl PurchaseRequisition {
    pub fn new(
        pr_number: String,
        requester_id: String,
        requester_name: String,
        department: Option<String>,
        notes: Option<String>,
    ) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4(),
            pr_number,
            requester_id,
            requester_name,
            department,
            status: PRStatus::Draft,
            line_items: Vec::new(),
            requested_at: now,
            approved_at: None,
            approved_by: None,
            notes,
            created_at: now,
            updated_at: now,
        }
    }

    pub fn add_line_item(&mut self, item: PRLineItem) {
        self.line_items.push(item);
        self.updated_at = Utc::now();
    }

    pub fn remove_line_item(&mut self, item_id: Uuid) {
        self.line_items.retain(|i| i.id != item_id);
        self.updated_at = Utc::now();
    }

    pub fn submit(&mut self) -> Result<(), DomainError> {
        if self.line_items.is_empty() {
            return Err(DomainError::Validation(
                "PR must have at least one line item".to_string(),
            ));
        }
        if self.status != PRStatus::Draft {
            return Err(DomainError::InvalidStatus(format!(
                "Cannot submit PR in {} status",
                self.status.as_str()
            )));
        }
        self.status = PRStatus::Pending;
        self.updated_at = Utc::now();
        Ok(())
    }

    pub fn approve(&mut self, approver_id: String) -> Result<(), DomainError> {
        if self.status != PRStatus::Pending {
            return Err(DomainError::InvalidStatus(format!(
                "Cannot approve PR in {} status",
                self.status.as_str()
            )));
        }
        self.status = PRStatus::Approved;
        self.approved_at = Some(Utc::now());
        self.approved_by = Some(approver_id);
        self.updated_at = Utc::now();
        Ok(())
    }

    pub fn reject(&mut self) -> Result<(), DomainError> {
        if self.status != PRStatus::Pending {
            return Err(DomainError::InvalidStatus(format!(
                "Cannot reject PR in {} status",
                self.status.as_str()
            )));
        }
        self.status = PRStatus::Rejected;
        self.updated_at = Utc::now();
        Ok(())
    }

    pub fn cancel(&mut self) -> Result<(), DomainError> {
        if self.status == PRStatus::Approved {
            return Err(DomainError::InvalidStatus(
                "Cannot cancel an approved PR".to_string(),
            ));
        }
        self.status = PRStatus::Cancelled;
        self.updated_at = Utc::now();
        Ok(())
    }
}

/// Purchase Order Line Item
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct POLineItem {
    pub id: Uuid,
    pub sku_id: Uuid,
    pub ordered_quantity: Quantity,
    pub received_quantity: Quantity,
    pub unit_price: i64,
    pub unit: String,
}

impl POLineItem {
    pub fn new(sku_id: Uuid, ordered_quantity: Quantity, unit_price: i64, unit: String) -> Self {
        Self {
            id: Uuid::new_v4(),
            sku_id,
            ordered_quantity,
            received_quantity: Quantity::zero(),
            unit_price,
            unit,
        }
    }

    pub fn receive(&mut self, quantity: Quantity) {
        self.received_quantity = self.received_quantity + quantity;
    }

    pub fn is_fully_received(&self) -> bool {
        self.received_quantity.value() >= self.ordered_quantity.value()
    }
}

/// Purchase Order Aggregate
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PurchaseOrder {
    pub id: Uuid,
    pub po_number: String,
    pub pr_id: Option<Uuid>,
    pub supplier_id: Option<Uuid>,
    pub supplier_name: String,
    pub supplier_contact: Option<String>,
    pub warehouse_id: Uuid,
    pub status: POStatus,
    pub order_date: NaiveDate,
    pub expected_delivery_date: Option<NaiveDate>,
    pub received_at: Option<DateTime<Utc>>,
    pub line_items: Vec<POLineItem>,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl PurchaseOrder {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        po_number: String,
        pr_id: Option<Uuid>,
        supplier_id: Option<Uuid>,
        supplier_name: String,
        supplier_contact: Option<String>,
        warehouse_id: Uuid,
        order_date: NaiveDate,
        expected_delivery_date: Option<NaiveDate>,
        notes: Option<String>,
    ) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4(),
            po_number,
            pr_id,
            supplier_id,
            supplier_name,
            supplier_contact,
            warehouse_id,
            status: POStatus::Draft,
            order_date,
            expected_delivery_date,
            received_at: None,
            line_items: Vec::new(),
            notes,
            created_at: now,
            updated_at: now,
        }
    }

    pub fn add_line_item(&mut self, item: POLineItem) {
        self.line_items.push(item);
        self.updated_at = Utc::now();
    }

    pub fn confirm(&mut self) -> Result<(), DomainError> {
        if self.line_items.is_empty() {
            return Err(DomainError::Validation(
                "PO must have at least one line item".to_string(),
            ));
        }
        if self.status != POStatus::Draft {
            return Err(DomainError::InvalidStatus(format!(
                "Cannot confirm PO in {} status",
                self.status.as_str()
            )));
        }
        self.status = POStatus::Confirmed;
        self.updated_at = Utc::now();
        Ok(())
    }

    pub fn cancel(&mut self) -> Result<(), DomainError> {
        if self.status == POStatus::Received {
            return Err(DomainError::InvalidStatus(
                "Cannot cancel a fully received PO".to_string(),
            ));
        }
        self.status = POStatus::Cancelled;
        self.updated_at = Utc::now();
        Ok(())
    }

    pub fn update_received_quantity(&mut self, sku_id: Uuid, received_qty: Quantity) {
        for item in &mut self.line_items {
            if item.sku_id == sku_id {
                item.received_quantity = item.received_quantity + received_qty;
            }
        }
        self.check_status();
        self.updated_at = Utc::now();
    }

    fn check_status(&mut self) {
        let total_ordered: i64 = self
            .line_items
            .iter()
            .map(|i| i.ordered_quantity.value())
            .sum();
        let total_received: i64 = self
            .line_items
            .iter()
            .map(|i| i.received_quantity.value())
            .sum();

        if total_received == 0 {
            self.status = POStatus::Confirmed;
        } else if total_received >= total_ordered {
            self.status = POStatus::Received;
            self.received_at = Some(Utc::now());
        } else {
            self.status = POStatus::PartiallyReceived;
        }
    }

    pub fn total_amount(&self) -> i64 {
        self.line_items
            .iter()
            .map(|i| i.ordered_quantity.value() * i.unit_price)
            .sum()
    }
}

/// Goods Receipt Line Item
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GRLineItem {
    pub id: Uuid,
    pub sku_id: Uuid,
    pub received_quantity: Quantity,
    pub unit: String,
    pub condition_notes: Option<String>,
    /// SN ที่รับเข้าคลังในบรรทัดนี้ (ว่างได้ถ้าสินค้าไม่ใช้ SN)
    pub serial_numbers: Vec<String>,
}

impl GRLineItem {
    pub fn new(
        sku_id: Uuid,
        received_quantity: Quantity,
        unit: String,
        condition_notes: Option<String>,
        serial_numbers: Vec<String>,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            sku_id,
            received_quantity,
            unit,
            condition_notes,
            serial_numbers,
        }
    }
}

/// Goods Receipt Aggregate
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GoodsReceipt {
    pub id: Uuid,
    pub gr_number: String,
    pub po_id: Option<Uuid>,
    pub warehouse_id: Uuid,
    pub received_by: String,
    pub received_at: DateTime<Utc>,
    pub status: GRStatus,
    pub line_items: Vec<GRLineItem>,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl GoodsReceipt {
    pub fn new(
        gr_number: String,
        po_id: Option<Uuid>,
        warehouse_id: Uuid,
        received_by: String,
        notes: Option<String>,
    ) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4(),
            gr_number,
            po_id,
            warehouse_id,
            received_by,
            received_at: now,
            status: GRStatus::Received,
            line_items: Vec::new(),
            notes,
            created_at: now,
            updated_at: now,
        }
    }

    pub fn add_line_item(&mut self, item: GRLineItem) {
        self.line_items.push(item);
        self.updated_at = Utc::now();
    }

    pub fn total_received_quantity(&self) -> i64 {
        self.line_items
            .iter()
            .map(|i| i.received_quantity.value())
            .sum()
    }
}
