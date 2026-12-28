use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{B}, {T}, Discard a card: Target creature gets -1/-1 until end of turn." (CR 602.2, 118.3)
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{B}").and(TAP).and(discard_cards(1)),
        effects::target_creature_gets::<-1, -1>,
        "{B}, {T}, Discard a card: Target creature gets -1/-1 until end of turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::PLAGUE_WITCH
};
