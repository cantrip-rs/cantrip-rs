use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{G}, {T}, Discard a card: Target creature gets +2/+2 until end of turn." (CR 602.2, 118.3)
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{G}").and(TAP).and(discard_cards(1)),
        effects::target_creature_gets::<2, 2>,
        "{G}, {T}, Discard a card: Target creature gets +2/+2 until end of turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::DEEPWOOD_DRUMMER
};
