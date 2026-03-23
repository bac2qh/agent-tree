use uuid::Uuid;

#[derive(Debug, Clone)]
pub enum TreeNodeKind {
    Group { name: String, is_expanded: bool },
    Session { id: Uuid },
}

#[derive(Debug, Clone)]
pub struct TreeNode {
    pub kind: TreeNodeKind,
    pub children: Vec<TreeNode>,
}

impl TreeNode {
    pub fn group(name: String, children: Vec<TreeNode>) -> Self {
        Self {
            kind: TreeNodeKind::Group {
                name,
                is_expanded: true,
            },
            children,
        }
    }

    pub fn session(id: Uuid) -> Self {
        Self {
            kind: TreeNodeKind::Session { id },
            children: vec![],
        }
    }

    #[allow(dead_code)]
    pub fn is_expanded(&self) -> bool {
        match &self.kind {
            TreeNodeKind::Group { is_expanded, .. } => *is_expanded,
            TreeNodeKind::Session { .. } => false,
        }
    }

    pub fn toggle_expand(&mut self) {
        if let TreeNodeKind::Group { is_expanded, .. } = &mut self.kind {
            *is_expanded = !*is_expanded;
        }
    }
}
