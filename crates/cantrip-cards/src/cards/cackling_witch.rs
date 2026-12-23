use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{X}{B}").and(TAP).and(discard_cards(1)),
        effects::target_creature_gets_x_times::<1, 0>,
        "{X}{B}, {T}, Discard a card: Target creature gets +X/+0 until end of turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::CACKLING_WITCH
};
