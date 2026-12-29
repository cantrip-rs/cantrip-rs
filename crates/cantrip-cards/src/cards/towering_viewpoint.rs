use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{3}"), effects::first_target_gains_flying, "Leap of Faith \u{2014} {3}: Target creature gains flying until end of turn.")
        .targets(&[targets::CREATURE])],
    ..oracle::TOWERING_VIEWPOINT
};
