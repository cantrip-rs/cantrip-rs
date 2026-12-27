use cantrip_api::*;
use cantrip_mechanics::{devoid, tokens};
use cantrip_oracle as oracle;

/// "Create two 1/1 colorless Eldrazi Scion creature tokens. They have "Sacrifice this token: Add {C}."" (CR 111.1): both made at
/// once, as one event.
pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    spell: spell(&[], tokens::create_eldrazi_scions::<2>),
    ..oracle::CALL_THE_SCIONS
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELDRAZI_SCION];
