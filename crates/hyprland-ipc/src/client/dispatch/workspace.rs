use std::fmt;

pub enum WorkspaceArg {
    Id { id: i32 },
    RelativeId { id: i32 },
    Name { name: String },
}

impl fmt::Display for WorkspaceArg {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Id { id } => write!(f, "{}", id),
            Self::RelativeId { id } => write!(f, "{:+}", id),
            Self::Name { name } => write!(f, "name:{}", name),
        }
    }
}
