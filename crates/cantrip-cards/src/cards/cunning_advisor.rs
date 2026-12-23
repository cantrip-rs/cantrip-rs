use cantrip_api::*;
use cantrip_mechanics::{combat, effects, targets};
use cantrip_oracle as oracle;

/// "{T}: Target opponent discards a card. Activate only during your turn, before attackers are declared." (CR 506.8a, 506.8d, 701.9a).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, effects::target_player_discards::<1>, "{T}: Target opponent discards a card. Activate only during your turn, before attackers are declared.")
        .targets(&[targets::OPPONENT])
        .condition(combat::during_your_turn_before_attackers)],
    ..oracle::CUNNING_ADVISOR
};
