use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::MAGECRAFT};
use cantrip_oracle as oracle;

/// "Magecraft \u{2014} Whenever you cast or copy an instant or sorcery spell, put a +1/+1 counter on target creature you control." (CR 207.2c, 603.2, 115.1, 122.1)
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(MAGECRAFT, effects::plus_one_counters_on_target::<1>, "Magecraft \u{2014} Whenever you cast or copy an instant or sorcery spell, put a +1/+1 counter on target creature you control.")
        .targets(&[targets::CREATURE_YOU_CONTROL])],
    ..oracle::KAROK_WRANGLER
};
