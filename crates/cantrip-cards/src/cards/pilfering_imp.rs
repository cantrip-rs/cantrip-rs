use cantrip_api::*;
use cantrip_mechanics::{hand, targets};
use cantrip_oracle as oracle;

/// "{1}{B}, {T}, Sacrifice this creature: Target opponent reveals their hand. You choose a nonland card from it. That player discards
/// that card. Activate only as a sorcery." (CR 701.9a, 701.20a): the whole hand is revealed, and a hand of lands alone loses nothing.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{B}").and(TAP).and(SACRIFICE_THIS),
        hand::target_opponent_discards_chosen_nonland,
        "{1}{B}, {T}, Sacrifice this creature: Target opponent reveals their hand. You choose a nonland card from it. That player discards that card. Activate only as a sorcery.",
    )
    .targets(&[targets::OPPONENT])
    .sorcery_speed()],
    ..oracle::PILFERING_IMP
};
