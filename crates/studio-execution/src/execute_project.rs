// Execute a ProjectTransaction through the controlled pipeline.
// 
// This is the main entry point for processing AI-originated changes per DEC-0018.
// Every AI change must go through this function — not direct TextEdit or file writes.
// 
// # Arguments
// - `transaction` - The ProjectTransaction to execute
// - `approval_obtained` - Whether human approval was obtained per G44
// 
// # Returns
// ValidationResult indicating success/failure and details
pub fn execute_project_transaction(transaction: &ProjectTransaction, approval_obtained: bool) -> ValidationResult {
    // Validate the transaction has required fields
    if transaction.transaction_id.is_empty() {
        return ValidationResult {
            success: false,
            message: "ProjectTransaction rejected: empty transaction_id".to_string(),
            details: Some("transaction_id must be populated".to_string()),
        };
    }

    if transaction.originator.is_empty() {
        return ValidationResult {
            success: false,
            message: "ProjectTransaction rejected: empty originator".to_string(),
            details: Some("originator must be 'ai' or developer name".to_string()),
        };
    }

    // G44: Human Approval Gate — check if this change requires human approval
    // If approval is required and not obtained, block the commit
    // If approval is required and obtained, proceed through pipeline
    // If approval is not required, proceed through pipeline (no approval needed)
    let requires_approval = requires_human_approval(&transaction.classification, &[])
        || transaction.target_files.iter().any(|f| {
            f.contains("config") || f.contains("secret") || f.contains(".yml") || f.contains(".yaml")
        });

    if requires_approval && !approval_obtained {
        // G44: Approval required but not obtained — block the commit
        // No TextEdit is applied without approval
        return ValidationResult {
            success: false,
            message: "ProjectTransaction blocked: human approval required per DEC-0007/G44".to_string(),
            details: Some("Destructive change or change to unopened file requires explicit human approval before commit. Obtain approval and re-submit via ProjectTransaction pipeline.".to_string()),
        };
    }

    // Proceed through the controlled pipeline (G42's TransactionEngine::commit)
    TransactionEngine::commit(transaction, approval_obtained)
}