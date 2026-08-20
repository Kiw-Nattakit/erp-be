# Task for worker

[Read from: /home/sandboxuser/workspace/rust-backend/context.md, /home/sandboxuser/workspace/rust-backend/plan.md]

You are a delegated subagent running from a fork of the parent session. Treat the inherited conversation as reference-only context, not a live thread to continue. Do not continue or answer prior messages as if they are waiting for a reply. Your sole job is to execute the task below and return a focused result for that task using your tools.

Task:
You are a Senior Rust Developer working on an Inventory Management System.

## Context
- Backend Rust Project: /home/sandboxuser/workspace/rust-backend/
- Plan file: /home/sandboxuser/workspace/inventory_plan.md
- Tech stack: Rust DDD with SeaORM, Axum, PostgreSQL

## Your Task: Build the COMPLETE Backend Rust DDD Architecture

Based on the inventory_plan.md, create the following modules:

### 1. WAREHOUSE MODULE
Create /home/sandboxuser/workspace/rust-backend/src/modules/warehouse/ with:
- domain/entity.rs, error.rs, repository.rs, mod.rs
- application/commands.rs, queries.rs, services.rs, dto.rs, mod.rs
- infrastructure/db/entity.rs, repository.rs, mod.rs
- presentation/rest/handler.rs, mod.rs
- lib.rs

### 2. SKU MODULE
Create /home/sandboxuser/workspace/rust-backend/src/modules/sku/ with same structure.

### 3. SUPPLIER MODULE  
Create /home/sandboxuser/workspace/rust-backend/src/modules/supplier/ with same structure.

### 4. PURCHASE MODULE
Create /home/sandboxuser/workspace/rust-backend/src/modules/purchase/ with same structure.

### 5. UPDATE INVENTORY MODULE
Enhance /home/sandboxuser/workspace/rust-backend/src/modules/inventory/ with stock management logic.

### 6. DATABASE MIGRATIONS
Create /home/sandboxuser/workspace/rust-backend/migration/src/:
- m20240101_000001_create_warehouse_table.rs
- m20240101_000002_create_sku_table.rs
- m20240101_000003_create_inventory_level_table.rs
- m20240101_000004_create_supplier_table.rs
- m20240101_000005_create_purchase_tables.rs
- m20240101_000006_create_transaction_tables.rs

### 7. UPDATE main.rs and Cargo.toml

## Technical Requirements
- Use thiserror for domain errors, chrono for DateTime, uuid for UUID
- Use sea_orm with async postgres
- Follow DDD pattern: Domain (pure), Application (use cases), Infrastructure (SeaORM), Presentation (Axum)
- No axum/sea_orm imports in domain layer
- All traits must be Send + Sync

Write COMPLETE code - no placeholders. Follow existing code style. Start now.

## Acceptance Contract
Acceptance level: checked
Completion is not accepted from prose alone. End with a structured acceptance report.

Criteria:
- criterion-1: Implement the requested change without widening scope
- criterion-2: Return evidence sufficient for an independent acceptance review

Required evidence: changed-files, tests-added, commands-run, residual-risks, no-staged-files

Review gate: required by reviewer.

Finish with a fenced JSON block tagged `acceptance-report` in this shape:
Use empty arrays when no items apply; array fields contain strings unless object entries are shown.
`criteriaSatisfied[].status` must be exactly one of: satisfied, not-satisfied, not-applicable.
`commandsRun[].result` must be exactly one of: passed, failed, not-run.
`manualNotes` and `notes` are optional strings; an empty string means no note and does not satisfy `manual-notes` evidence.
```acceptance-report
{
  "criteriaSatisfied": [
    {
      "id": "criterion-1",
      "status": "satisfied",
      "evidence": "specific proof"
    },
    {
      "id": "criterion-2",
      "status": "satisfied",
      "evidence": "specific proof"
    }
  ],
  "changedFiles": [
    "src/file.ts"
  ],
  "testsAddedOrUpdated": [
    "test/file.test.ts"
  ],
  "commandsRun": [
    {
      "command": "command",
      "result": "passed",
      "summary": "short result"
    }
  ],
  "validationOutput": [
    "validation output or concise summary"
  ],
  "residualRisks": [
    "none"
  ],
  "noStagedFiles": true,
  "diffSummary": "short description of the diff",
  "reviewFindings": [
    "blocker: file.ts:12 - issue found, or no blockers"
  ],
  "manualNotes": "anything else the parent should know"
}
```