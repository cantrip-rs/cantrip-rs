use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::MAGECRAFT};
use cantrip_oracle as oracle;

/// "Magecraft \u{2014} Whenever you cast or copy an instant or sorcery spell, target creature gets +1/+0 until end of turn." (CR 207.2c, 603.2, 115.1, 611.2a)
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(MAGECRAFT, effects::target_creature_gets::<1, 0>, "Magecraft \u{2014} Whenever you cast or copy an instant or sorcery spell, target creature gets +1/+0 until end of turn.")
        .targets(&[targets::CREATURE])],
    ..oracle::SILVERQUILL_APPRENTICE
};
