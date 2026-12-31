use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::MAGECRAFT};
use cantrip_oracle as oracle;

/// "Magecraft \u{2014} Whenever you cast or copy an instant or sorcery spell, this creature gets +2/+2 until end of turn." (CR 207.2c, 603.2, 611.2a)
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(MAGECRAFT, effects::this_gets::<2, 2>, "Magecraft \u{2014} Whenever you cast or copy an instant or sorcery spell, this creature gets +2/+2 until end of turn.")],
    ..oracle::CLEVER_LUMIMANCER
};
