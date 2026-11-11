//! Report engine (F2) — checklist ต่อระบบ + กติกาการกรอก
//!
//! ระบบเดิมเก็บ checklist เป็น **คอลัมน์** (`tbl_report_cctv.cctv1_1`, `tbl_report_vsat.vsat2_9`, …)
//! 5 ตาราง ~140 คอลัมน์ → เพิ่มข้อตรวจใหม่ต้อง ALTER TABLE
//!
//! ที่นี่เก็บเป็น **template + answers map** (`{ code: value }`) ตาม
//! `docs/LEGACY_SUPPORT_PROCESS.md` §4 P1 / §7 F2:
//!
//! - `service_report_templates` = นิยามข้อตรวจ (เพิ่มใหม่ได้ด้วย INSERT ไม่ต้อง migration)
//! - `service_job_reports.answers` = ค่าที่กรอกจริง (jsonb)
//! - ชนิดข้อตรวจที่รองรับ ดู [`ItemKind`] — ค่าที่เก็บเป็น string เสมอ
//!   (`"pass"`, `"red"`, `"checked"`, `"4"`, `"2026-05-10"`, ข้อความอิสระ)
//!
//! กติกา: ห้ามส่ง code ที่ไม่มีใน template, ค่าต้องอยู่ในชุดที่ชนิดนั้นอนุญาต
//! และตอน **submit** ต้องตอบครบทุกข้อที่ `required` (ค่าเริ่มต้น = true)

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::error::DomainError;

/// ชนิดข้อตรวจ — ตรงกับที่ CI3 ใช้ใน 5 view รายงาน
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ItemKind {
    /// `Pass / Not Pass`
    PassFail,
    /// `Green / Red`
    GreenRed,
    /// `Checked / Not Checked`
    Checked,
    /// ให้คะแนน 1–5 (PMS เดิม)
    Score15,
    /// วันที่ `YYYY-MM-DD`
    Date,
    /// ข้อความอิสระ
    Text,
    /// ตัวเลข
    Number,
}

impl ItemKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            ItemKind::PassFail => "pass_fail",
            ItemKind::GreenRed => "green_red",
            ItemKind::Checked => "checked",
            ItemKind::Score15 => "score_1_5",
            ItemKind::Date => "date",
            ItemKind::Text => "text",
            ItemKind::Number => "number",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_lowercase().as_str() {
            "pass_fail" => Some(ItemKind::PassFail),
            "green_red" => Some(ItemKind::GreenRed),
            "checked" => Some(ItemKind::Checked),
            "score_1_5" => Some(ItemKind::Score15),
            "date" => Some(ItemKind::Date),
            "text" => Some(ItemKind::Text),
            "number" => Some(ItemKind::Number),
            _ => None,
        }
    }

    /// ชุดค่าที่อนุญาต (None = ค่าอิสระ)
    pub fn allowed_values(&self) -> Option<&'static [&'static str]> {
        match self {
            ItemKind::PassFail => Some(&["pass", "fail"]),
            ItemKind::GreenRed => Some(&["green", "red"]),
            ItemKind::Checked => Some(&["checked", "not_checked"]),
            ItemKind::Score15 => Some(&["1", "2", "3", "4", "5"]),
            ItemKind::Date | ItemKind::Text | ItemKind::Number => None,
        }
    }

    /// ตรวจค่าหนึ่งค่า
    pub fn validate_value(&self, code: &str, value: &str) -> Result<(), DomainError> {
        if let Some(allowed) = self.allowed_values() {
            if !allowed.contains(&value) {
                return Err(DomainError::Validation(format!(
                    "ค่าของ {code} ต้องเป็นหนึ่งใน [{}] (ได้รับ: {value})",
                    allowed.join(", ")
                )));
            }
            return Ok(());
        }
        match self {
            ItemKind::Date => {
                chrono::NaiveDate::parse_from_str(value, "%Y-%m-%d").map_err(|_| {
                    DomainError::Validation(format!("{code} ต้องเป็นวันที่รูปแบบ YYYY-MM-DD"))
                })?;
            }
            ItemKind::Number => {
                value
                    .parse::<f64>()
                    .map_err(|_| DomainError::Validation(format!("{code} ต้องเป็นตัวเลข")))?;
            }
            ItemKind::Text => {
                if value.chars().count() > 2000 {
                    return Err(DomainError::Validation(format!(
                        "{code} ยาวเกิน 2000 ตัวอักษร"
                    )));
                }
            }
            _ => {}
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeaderField {
    pub code: String,
    pub label: String,
    #[serde(default = "default_kind")]
    pub kind: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportItem {
    pub code: String,
    pub label: String,
    #[serde(default = "default_kind")]
    pub kind: String,
    /// รหัสคอลัมน์ของระบบเดิม (ไว้อ้างอิง/พิมพ์แบบเดิม)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub legacy: Option<String>,
    #[serde(default = "default_required")]
    pub required: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportSection {
    pub code: String,
    pub title: String,
    #[serde(default)]
    pub items: Vec<ReportItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportTemplate {
    pub key: String,
    pub name: String,
    #[serde(default)]
    pub product: Option<String>,
    #[serde(default)]
    pub header_fields: Vec<HeaderField>,
    #[serde(default)]
    pub sections: Vec<ReportSection>,
}

impl ReportTemplate {
    pub fn items(&self) -> impl Iterator<Item = &ReportItem> {
        self.sections.iter().flat_map(|s| s.items.iter())
    }

    pub fn item(&self, code: &str) -> Option<&ReportItem> {
        self.items().find(|i| i.code == code)
    }

    pub fn header_field(&self, code: &str) -> Option<&HeaderField> {
        self.header_fields.iter().find(|f| f.code == code)
    }

    /// code ที่ยังไม่ได้ตอบ (เฉพาะข้อที่ required)
    pub fn missing_required(&self, answers: &BTreeMap<String, String>) -> Vec<String> {
        self.items()
            .filter(|item| item.required)
            .filter(|item| {
                answers
                    .get(&item.code)
                    .map(|v| v.trim().is_empty())
                    .unwrap_or(true)
            })
            .map(|item| format!("{} ({})", item.code, item.label))
            .collect()
    }

    /// ตรวจ header + answers ทั้งชุด
    pub fn validate(
        &self,
        header: &BTreeMap<String, String>,
        answers: &BTreeMap<String, String>,
    ) -> Result<(), DomainError> {
        for (code, value) in header {
            let field = self.header_field(code).ok_or_else(|| {
                DomainError::Validation(format!("template {} ไม่มีหัวข้อ {code}", self.key))
            })?;
            let kind = ItemKind::parse(&field.kind).unwrap_or(ItemKind::Text);
            kind.validate_value(code, value)?;
        }

        for (code, value) in answers {
            let item = self.item(code).ok_or_else(|| {
                DomainError::Validation(format!("template {} ไม่มีข้อตรวจ {code}", self.key))
            })?;
            let kind = ItemKind::parse(&item.kind).unwrap_or(ItemKind::Text);
            kind.validate_value(code, value)?;
        }
        Ok(())
    }

    /// ตรวจว่ากรองครบก่อน submit
    pub fn ensure_complete(&self, answers: &BTreeMap<String, String>) -> Result<(), DomainError> {
        let missing = self.missing_required(answers);
        if missing.is_empty() {
            Ok(())
        } else {
            Err(DomainError::ReportIncomplete { missing })
        }
    }
}

/// สถานะของรายงานผล
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReportStatus {
    Draft,
    Submitted,
}

impl ReportStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            ReportStatus::Draft => "draft",
            ReportStatus::Submitted => "submitted",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_lowercase().as_str() {
            "draft" => Some(ReportStatus::Draft),
            "submitted" => Some(ReportStatus::Submitted),
            _ => None,
        }
    }
}

fn default_kind() -> String {
    "text".to_string()
}

fn default_required() -> bool {
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn template() -> ReportTemplate {
        serde_json::from_str(
            r#"{
                "key": "cctv",
                "name": "CCTV",
                "header_fields": [{"code": "nvr_ip", "label": "NVR IP", "kind": "text"}],
                "sections": [{"code": "1.1", "title": "Equipment", "items": [
                    {"code": "1.1.1", "label": "Camera", "kind": "pass_fail", "legacy": "cctv1_1"},
                    {"code": "1.1.3", "label": "NVR", "kind": "green_red"},
                    {"code": "1.1.4", "label": "Rack", "kind": "checked", "required": false}
                ]}]
            }"#,
        )
        .unwrap()
    }

    #[test]
    fn rejects_unknown_item_code() {
        let t = template();
        let mut answers = BTreeMap::new();
        answers.insert("9.9.9".to_string(), "pass".to_string());
        assert!(t.validate(&BTreeMap::new(), &answers).is_err());
    }

    #[test]
    fn rejects_value_outside_allowed_set() {
        let t = template();
        let mut answers = BTreeMap::new();
        answers.insert("1.1.1".to_string(), "maybe".to_string());
        assert!(t.validate(&BTreeMap::new(), &answers).is_err());
    }

    #[test]
    fn requires_every_required_item_on_submit() {
        let t = template();
        let mut answers = BTreeMap::new();
        answers.insert("1.1.1".to_string(), "pass".to_string());
        let err = t.ensure_complete(&answers).unwrap_err();
        match err {
            DomainError::ReportIncomplete { missing } => {
                assert_eq!(missing.len(), 1);
                assert!(missing[0].starts_with("1.1.3"));
            }
            other => panic!("unexpected error: {other}"),
        }

        answers.insert("1.1.3".to_string(), "green".to_string());
        // 1.1.4 เป็น required:false จึงไม่ต้องตอบ
        t.ensure_complete(&answers).unwrap();
    }

    #[test]
    fn date_and_number_are_validated() {
        assert!(ItemKind::Date.validate_value("d", "2026-05-10").is_ok());
        assert!(ItemKind::Date.validate_value("d", "10/05/2026").is_err());
        assert!(ItemKind::Number.validate_value("n", "12.5").is_ok());
        assert!(ItemKind::Number.validate_value("n", "abc").is_err());
    }

    #[test]
    fn score_is_limited_to_one_to_five() {
        assert!(ItemKind::Score15.validate_value("pms1", "5").is_ok());
        assert!(ItemKind::Score15.validate_value("pms1", "6").is_err());
    }
}
