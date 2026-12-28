use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{U}").and(TAP).and(discard_cards(1)),
        effects::first_target_gains_flying,
        "{U}, {T}, Discard a card: Target creature gains flying until end of turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::BALLOON_PEDDLER
};
