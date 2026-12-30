use cantrip_api::*;
use cantrip_mechanics::{combat, effects, targets};
use cantrip_oracle as oracle;

/// "{T}: Destroy target tapped creature. Activate only during your turn, before attackers are declared." (CR 506.8a, 506.8d):
/// the target must be tapped as the ability is put on the stack and as it resolves (CR 608.2b).
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, effects::destroy_first_target, "{T}: Destroy target tapped creature. Activate only during your turn, before attackers are declared.")
            .targets(&[targets::TAPPED_CREATURE])
            .condition(combat::during_your_turn_before_attackers),
    ],
    ..oracle::KINGS_ASSASSIN
};
