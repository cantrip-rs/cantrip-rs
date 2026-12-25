use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{T}, Sacrifice this creature: Target opponent discards a card. Activate only as a sorcery." (CR 701.9a, 118.3, 602.5d): the Steward
/// is tapped and sacrificed as the cost, and the opponent chooses the card they discard.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP.and(SACRIFICE_THIS),
        effects::target_player_discards::<1>,
        "{T}, Sacrifice this creature: Target opponent discards a card. Activate only as a sorcery.",
    )
    .targets(&[targets::OPPONENT])
    .sorcery_speed()],
    ..oracle::LILIANAS_STEWARD
};
