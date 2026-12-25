#![forbid(unsafe_code)]

pub mod bridge;
pub mod serialize;
pub mod trivia;

use rowan::{GreenNode, GreenNodeBuilder, Language, SyntaxNode};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u16)]
pub enum SyntaxKind {
    Root = 0,
    Element,
    Attribute,
    Ident,
    StringLit,
    Equals,
    LBracket,
    RBracket,
    Whitespace,
    Comment,
    Error,
    Other,
}

impl SyntaxKind {
    pub fn as_u16(self) -> u16 {
        self as u16
    }

    pub fn from_u16(raw: u16) -> Self {
        match raw {
            0 => SyntaxKind::Root,
            1 => SyntaxKind::Element,
            2 => SyntaxKind::Attribute,
            3 => SyntaxKind::Ident,
            4 => SyntaxKind::StringLit,
            5 => SyntaxKind::Equals,
            6 => SyntaxKind::LBracket,
            7 => SyntaxKind::RBracket,
            8 => SyntaxKind::Whitespace,
            9 => SyntaxKind::Comment,
            10 => SyntaxKind::Error,
            _ => SyntaxKind::Other,
        }
    }
}

impl From<SyntaxKind> for rowan::SyntaxKind {
    fn from(kind: SyntaxKind) -> Self {
        Self(kind.as_u16())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum OmniLang {}

impl Language for OmniLang {
    type Kind = SyntaxKind;

    fn kind_from_raw(raw: rowan::SyntaxKind) -> Self::Kind {
        SyntaxKind::from_u16(raw.0)
    }

    fn kind_to_raw(kind: Self::Kind) -> rowan::SyntaxKind {
        kind.into()
    }
}

pub type OmniNode = SyntaxNode<OmniLang>;

pub use rowan::{TextRange as Range, TextSize as Size};

/// Convenience: build a root node from a green node.
pub fn root_from_green(green: GreenNode) -> OmniNode {
    OmniNode::new_root(green)
}

/// Convenience: a builder that starts a Root node.
pub fn start_root() -> (GreenNodeBuilder<'static>, ()) {
    let mut b = GreenNodeBuilder::new();
    b.start_node(SyntaxKind::Root.into());
    (b, ())
}
