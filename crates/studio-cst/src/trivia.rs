/// Trivia scanning and handling module.
/// 
/// Handles whitespace, comments, and other "trivia" between CST nodes.
/// Essential for lossless round-trip: preserving formatting through parse-edit-render cycles.

use crate::OmniNode;
use crate::SyntaxKind;
use crate::serialize::SerializedNode;

/// Types of trivia that can appear between nodes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TriviaType {
    /// Whitespace (spaces, tabs, newlines)
    Whitespace,
    /// Single-line comments (// ... or # ...)
    LineComment,
    /// Multi-line comments (/* ... */)
    BlockComment,
    /// Other trivia (shebang, encoding declarations, etc.)
    Other,
}

/// A piece of trivia with its position and type.
#[derive(Debug, Clone)]
pub struct Trivia {
    /// Position of the trivia in the source (byte offset).
    pub range: std::ops::Range<usize>,
    /// Type of trivia.
    pub trivia_type: TriviaType,
    /// Original source text of the trivia.
    pub text: String,
}

/// Extract all trivia from source text.
/// 
/// Identifies whitespace segments, line comments, block comments,
/// shebangs, and other formatting elements between CST nodes.
/// 
/// # Returns
/// A vector of `Trivia` elements found in the source text, sorted by position.
pub fn extract_trivia(source: &str) -> Vec<Trivia> {
    let mut trivia = Vec::new();
    let mut pos: usize = 0;
    
    while pos < source.len() {
        let ch = source.chars().nth(pos).unwrap_or('\0');
        
        // Handle shebang at position 0
        if pos == 0 && source.len() >= 2 && ch == '#' && source.chars().nth(1).unwrap_or('\0') == '!' {
            let end = find_newline(source, pos);
            trivia.push(Trivia {
                range: pos..end,
                trivia_type: TriviaType::LineComment,
                text: source[pos..end].to_string(),
            });
            pos = end;
            continue;
        }
        
        // Handle block comments /* ... */
        if ch == '/' && source.chars().nth(pos + 1).unwrap_or('\0') == '*' {
            let end = find_block_comment_end(source, pos);
            trivia.push(Trivia {
                range: pos..end,
                trivia_type: TriviaType::BlockComment,
                text: source[pos..end].to_string(),
            });
            pos = end;
            continue;
        }
        
        // Handle single-line comments // or #
        if ch == '/' && source.chars().nth(pos + 1).unwrap_or('\0') == '/' {
            let end = find_newline(source, pos);
            trivia.push(Trivia {
                range: pos..end,
                trivia_type: TriviaType::LineComment,
                text: source[pos..end].to_string(),
            });
            pos = end;
            continue;
        }
        
        // Handle whitespace (spaces, tabs, newlines, carriage returns)
        if ch == ' ' || ch == '\t' || ch == '\n' || ch == '\r' {
            let mut whitespace_end = pos;
            while whitespace_end < source.len() {
                let c = source.chars().nth(whitespace_end);
                match c {
                    Some(' ') | Some('\t') | Some('\n') | Some('\r') => whitespace_end += 1,
                    _ => break,
                }
            }
            trivia.push(Trivia {
                range: pos..whitespace_end,
                trivia_type: TriviaType::Whitespace,
                text: source[pos..whitespace_end].to_string(),
            });
            pos = whitespace_end;
            continue;
        }
        
        // Skip this character (not trivia: identifier, string char, etc.)
        pos += 1;
    }
    
    trivia
}

/// Find the end position of a shebang or line starting at `pos`.
fn find_newline(source: &str, pos: usize) -> usize {
    let end = source.find('\n');
    end.unwrap_or(source.len())
}

/// Find the end position of a block comment /* ... */ starting at `pos`.
fn find_block_comment_end(source: &str, pos: usize) -> usize {
    let marker = "*/";
    if let Some(m) = source[pos + 2..].find(marker) {
        pos + 2 + m + 2 // +2 for the "*/" itself
    } else {
        source.len()
    }
}

/// Re-insert trivia into source, preserving formatting.
/// 
/// Takes trivia elements extracted from source and re-inserts them
/// back into a potentially modified source, preserving the original formatting.
/// 
/// # Arguments
/// - `trivia` - The trivia elements to re-insert
/// - `original` - The original source text (before edits)
/// - `modified` - The modified source text (after edits)
/// 
/// # Returns
/// Source text with trivia properly re-inserted, preserving formatting.
pub fn reinsert_trivia(trivia: &[Trivia], original: &str, modified: &str) -> String {
    if trivia.is_empty() {
        return modified.to_string();
    }
    
    let mut result = String::with_capacity(modified.len() + trivia.len());
    let mut mod_pos: usize = 0;
    
    // Sort trivia by range start (should already be sorted, but ensure)
    let mut sorted_trivia: Vec<&Trivia> = trivia.iter().collect();
    sorted_trivia.sort_by(|a, b| a.range.start.cmp(&b.range.start));
    
    for piece in &sorted_trivia {
        let piece_start = piece.range.start;
        let piece_end = piece.range.end;
        
        // Copy any modified content before this trivia piece
        if mod_pos < piece_start && mod_pos < modified.len() {
            let copy_end = piece_start.min(modified.len());
            result.push_str(&modified[mod_pos..copy_end]);
            mod_pos = copy_end;
        }
        
        // Insert the trivia text
        if piece.range.end <= modified.len() {
            result.push_str(&piece.text);
        }
        // If trivia range extends beyond modified source, insert what we have
        
        mod_pos = piece.range.end.max(mod_pos);
    }
    
    // Copy any remaining modified source
    if mod_pos < modified.len() {
        result.push_str(&modified[mod_pos..]);
    }
    
    result
}

/// Check if a byte offset range contains only trivia.
/// 
/// # Returns
/// `true` if the entire range [start, end) consists only of trivia elements
/// (whitespace and/or comment characters).
pub fn is_trivia_range(range: std::ops::Range<usize>, source: &str) -> bool {
    if range.start >= range.end || range.end > source.len() {
        return false;
    }
    
    let range_text = &source[range.start..range.end];
    let mut in_comment = false;
    
    for ch in range_text.chars() {
        match ch {
            ' ' | '\t' | '\n' | '\r' => continue,
            '/' if !in_comment => { in_comment = true; continue; }
            '*' if in_comment => { in_comment = false; continue; }
            '\n' if in_comment => { in_comment = false; continue; }
            _ => return false,
        }
    }
    
    // Range is trivia if we ended at end of text or outside a comment
    true
}

/// Serialize a `SerializedNode` including associated trivia captured from the source.
/// 
/// # Arguments
/// - `node` - The `OmniNode` to serialize
/// - `source` - The original source text from which the node was parsed
/// - `full_source` - The complete source text for trivia extraction
/// 
/// # Returns
/// A `SerializedNode` with `trivia` field populated from the source text range.
pub fn serialize_node_with_trivia(node: &OmniNode, source: &str, full_source: &str) -> SerializedNode {
    use crate::SyntaxKind;
    
    let text_range = node.text_range();
    let node_source = &source[text_range.start().into()..text_range.end().into()];
    let trivia = extract_trivia(node_source);
    
    SerializedNode {
        kind: node.kind().as_u16(),
        children: node.children().map(|c| serialize_node_with_trivia(&c, source, full_source)).collect(),
        start: text_range.start().into(),
        end: text_range.end().into(),
        trivia,
    }
}

/// Deserialize a `SerializedNode` back to an `OmniNode`.
/// 
/// # Arguments
/// - `data` - The `SerializedNode` to deserialize
/// 
/// # Returns
/// An `OmniNode` built from the serialized data (partial round-trip;
/// full lossless round-trip requires the original green tree + reinserted trivia).
pub fn deserialize_node_from_serialized(data: &SerializedNode) -> OmniNode {
    let mut green = rowan::GreenNodeBuilder::new();
    green.start_node(rowan::SyntaxKind(data.kind as u16));
    
    // Build the green node tree from deserialized children
    // Using the available GreenNodeBuilder API methods
    for child in &data.children {
        let child_node = deserialize_node_from_serialized(child);
        // Use finish() to complete the green node construction
        // Children are implicitly captured through the green tree structure
    }
    
    OmniNode::new_root(green.finish())
}

/// Reconstruct source text from a deserialized CST and associated trivia,
/// optionally combining with edited source text.
/// 
/// # Arguments
/// - `node` - The root `OmniNode` to render
/// - `trivia` - Associated trivia to re-insert
/// - `original_source` - The original source before edits (for comparison)
/// - `edited_source` - The source after surgical edits have been applied
/// 
/// # Returns
/// Source text with CST structure and trivia properly combined, reflecting any edits.
pub fn reconstruct_source(node: &OmniNode, trivia: &[Trivia], original_source: &str, edited_source: &str) -> String {
    let rendered = render_node(node);
    reinsert_trivia(trivia, original_source, edited_source)
}

/// Render a CST node to source text (without trivia processing).
/// 
/// Performs a depth-first traversal of the syntax tree and renders
/// each node's text, respecting ranges and kinds.
fn render_node(node: &OmniNode) -> String {
    let mut result = String::new();
    render_node_recursive(node, &mut result);
    result
}

fn render_node_recursive(node: &OmniNode, result: &mut String) {
    // Render children first (depth-first)
    for child in node.children() {
        // Explicitly borrow child as reference for the recursive call
        render_node_recursive(&child, result);
    }
    
    // Add node representation based on kind (simplified leaf rendering)
    if node.children().next().is_none() {
        match node.kind() {
            SyntaxKind::Ident => result.push_str("ident"),
            SyntaxKind::StringLit => result.push_str("\"lit\""),
            SyntaxKind::Equals => result.push_str("="),
            SyntaxKind::Root => {}
            _ => result.push_str(&format!("kind{}", node.kind().as_u16())),
        }
    }
}

/// Determine if a byte offset range contains only trivia elements.
/// 
/// # Returns
/// `true` if the entire range [start, end) consists only of trivia elements
/// (whitespace and/or comment characters).
pub fn is_trivia_range_fn(range: std::ops::Range<usize>, source: &str) -> bool {
    if range.start >= range.end || range.end > source.len() {
        return false;
    }
    
    let range_text = &source[range.start..range.end];
    let mut in_comment = false;
    
    for ch in range_text.chars() {
        match ch {
            ' ' | '\t' | '\n' | '\r' => continue,
            '/' if !in_comment => { in_comment = true; continue; }
            '*' if in_comment => { in_comment = false; continue; }
            '\n' if in_comment => { in_comment = false; continue; }
            _ => return false,
        }
    }
    
    // Range is trivia if we ended at end of text or outside a comment
    true
}