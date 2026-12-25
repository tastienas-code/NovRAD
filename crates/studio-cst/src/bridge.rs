/// Bridge module for CST interoperability.
/// 
/// Provides conversions between rowan green/red nodes and OmniNode/SyntaxNode.
/// Used by the serializer and trivia modules.

use crate::SyntaxKind;
use crate::OmniLang;
use rowan::{GreenNode, GreenNodeBuilder, SyntaxNode};

/// Convert a rowan GreenNode to an OmniNode.
pub fn green_to_omni_node(green: GreenNode) -> SyntaxNode<OmniLang> {
    SyntaxNode::new_root(green)
}

/// Start a new Root node builder.
pub fn start_root_node() -> GreenNodeBuilder<'static> {
    let mut b = GreenNodeBuilder::new();
    b.start_node(SyntaxKind::Root.into());
    b
}
