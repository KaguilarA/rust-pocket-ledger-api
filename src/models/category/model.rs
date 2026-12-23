use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
pub enum Category {
    Comida,
    Transporte,
    Hogar,
    Ocio,
    Otros,
}

impl Category {
    pub const ALL: [Self; 5] = [
        Self::Comida,
        Self::Transporte,
        Self::Hogar,
        Self::Ocio,
        Self::Otros,
    ];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Comida => "Comida",
            Self::Transporte => "Transporte",
            Self::Hogar => "Hogar",
            Self::Ocio => "Ocio",
            Self::Otros => "Otros",
        }
    }
}
