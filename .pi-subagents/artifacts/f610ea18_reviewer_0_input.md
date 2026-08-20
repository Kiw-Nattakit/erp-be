# Task for reviewer

[Read from: /home/sandboxuser/workspace/rust-backend/plan.md, /home/sandboxuser/workspace/rust-backend/progress.md]

You are a Professional Code Reviewer & Security Auditor for a Rust Backend.

## Context
- Project: /home/sandboxuser/workspace/rust-backend/
- Focus: Inventory Management System with DDD architecture

## Your Task: Review the codebase for Security and Performance issues

### CRITICAL FOCUS AREAS:

1. **Database Transaction Security (MOST IMPORTANT)**
   - Review how stock adjustments work - MUST use proper transactions
   - Check for race conditions in concurrent stock updates
   - Verify optimistic locking (version field) is properly implemented
   - Ensure negative stock prevention at both DB and application level
   - Check idempotency key handling for duplicate transaction prevention

2. **Stock Adjustment Operations**
   - Review adjust_stock logic in /home/sandboxuser/workspace/rust-backend/src/modules/inventory/
   - Review transfer logic in /home/sandboxuser/workspace/rust-backend/src/modules/transfer/
   - Review goods receipt logic in /home/sandboxuser/workspace/rust-backend/src/modules/purchase/
   - Verify all stock operations are wrapped in database transactions

3. **Domain Layer Purity**
   - Verify domain layer has NO infrastructure imports (axum, sea_orm)
   - Check repository traits are properly defined

4. **Error Handling**
   - Verify proper error types using thiserror
   - Check error propagation doesn't leak sensitive info

5. **Code Completeness**
   - Check for TODO/FIXME/placeholder comments
   - Verify all modules have proper implementations

### Key Files to Review:
- /home/sandboxuser/workspace/rust-backend/src/modules/inventory/src/infrastructure/repository.rs
- /home/sandboxuser/workspace/rust-backend/src/modules/transfer/src/infrastructure/repository.rs  
- /home/sandboxuser/workspace/rust-backend/src/modules/purchase/src/infrastructure/repository.rs
- /home/sandboxuser/workspace/rust-backend/migration/src/*.rs (all migration files)
- /home/sandboxuser/workspace/rust-backend/src/modules/*/src/domain/mod.rs

### Output Format:
Provide a detailed review with:
1. SECURITY VULNERABILITIES (if any)
2. PERFORMANCE ISSUES (if any)
3. DATABASE TRANSACTION PROBLEMS (if any)
4. CODE QUALITY ISSUES (if any)

For each issue found, provide:
- File path and line number
- Issue description
- Severity (CRITICAL/HIGH/MEDIUM/LOW)
- Recommended fix

## IMPORTANT
If NO critical issues are found, respond with:
[STATUS: PASS]

If issues ARE found, respond with:
[STATUS: FAIL]
<List of issues>

## Acceptance Contract
Acceptance level: attested
Completion is not accepted from prose alone. End with a structured acceptance report.

Criteria:
- criterion-1: Return concrete findings with file paths and severity when applicable

Required evidence: review-findings, residual-risks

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