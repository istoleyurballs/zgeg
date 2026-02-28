use std::sync::Arc;

use crate::parser::{GreenTree, ZgegKind};

pub trait AstNode: Sized {
    fn cast(syntax: &Arc<GreenTree>) -> Option<Self>;
    fn syntax(&self) -> &GreenTree;
}

pub struct File {
    syntax: Arc<GreenTree>,
}

impl AstNode for File {
    fn cast(syntax: &Arc<GreenTree>) -> Option<Self> {
        match syntax.kind()? {
            ZgegKind::FILE => Some(Self {
                syntax: syntax.clone(),
            }),
            _ => None,
        }
    }
    fn syntax(&self) -> &GreenTree {
        &self.syntax
    }
}

impl File {
    pub fn items(&self) -> impl Iterator<Item = Item> + use<'_> {
        self.syntax.children().filter_map(Item::cast)
    }
}

pub enum Item {
    Function(ItemFunction),
}

impl AstNode for Item {
    fn cast(syntax: &Arc<GreenTree>) -> Option<Self> {
        match syntax.kind()? {
            ZgegKind::ITEM => {
                let child = syntax.only_child()?;
                Some(Self::Function(ItemFunction::cast(child)?))
            }
            _ => None,
        }
    }
    fn syntax(&self) -> &GreenTree {
        match self {
            Self::Function(f) => f.syntax(),
        }
    }
}

pub struct ItemFunction {
    syntax: Arc<GreenTree>,
}

impl AstNode for ItemFunction {
    fn cast(syntax: &Arc<GreenTree>) -> Option<Self> {
        match syntax.kind()? {
            ZgegKind::ITEM_FUNCTION => Some(Self {
                syntax: syntax.clone(),
            }),
            _ => None,
        }
    }
    fn syntax(&self) -> &GreenTree {
        &self.syntax
    }
}
