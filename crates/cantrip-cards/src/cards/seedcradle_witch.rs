use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{G}{W}"),
        effects::target_creature_gets_and_untaps::<3, 3>,
        "{2}{G}{W}: Target creature gets +3/+3 until end of turn. Untap that creature.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::SEEDCRADLE_WITCH
};
