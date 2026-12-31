use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::MAGECRAFT};
use cantrip_oracle as oracle;

/// "Magecraft — Whenever you cast or copy an instant or sorcery spell, creatures you control get +1/+1 until end of turn." (CR
/// 207.2c, 603.2, 611.2c): the creatures are those you control as it resolves.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        MAGECRAFT,
        effects::creatures_you_control_get::<1, 1>,
        "Magecraft \u{2014} Whenever you cast or copy an instant or sorcery spell, creatures you control get +1/+1 until end of turn.",
    )],
    ..oracle::LEONIN_LIGHTSCRIBE
};
