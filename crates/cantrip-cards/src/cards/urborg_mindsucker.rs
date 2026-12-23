use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{B}, Sacrifice this creature: Target opponent discards a card at random. Activate only as a sorcery." (CR 701.9b, 118.3, 608.2b):
/// the cost sacrifices the Mindsucker itself, and the card is picked at random from the opponent's hand.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{B}").and(SACRIFICE_THIS),
        effects::target_player_discards_at_random::<1>,
        "{B}, Sacrifice this creature: Target opponent discards a card at random. Activate only as a sorcery.",
    )
    .targets(&[targets::OPPONENT])
    .sorcery_speed()],
    ..oracle::URBORG_MINDSUCKER
};
