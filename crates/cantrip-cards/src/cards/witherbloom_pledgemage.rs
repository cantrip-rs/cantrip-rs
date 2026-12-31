use cantrip_api::*;
use cantrip_mechanics::{effects::gain_one_life, triggers::MAGECRAFT};
use cantrip_oracle as oracle;

/// "Magecraft — Whenever you cast or copy an instant or sorcery spell, you gain 1 life." (CR 207.2c, 603.2, 119.3)
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(MAGECRAFT, gain_one_life, "Magecraft \u{2014} Whenever you cast or copy an instant or sorcery spell, you gain 1 life.")],
    ..oracle::WITHERBLOOM_PLEDGEMAGE
};
