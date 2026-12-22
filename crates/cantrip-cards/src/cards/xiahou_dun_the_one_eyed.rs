use cantrip_api::*;
use cantrip_mechanics::{combat, effects, targets, your_turn};
use cantrip_oracle as oracle;

/// "Activate only during your turn, before attackers are declared" (CR 602.5b, 506.8a).
fn your_turn_before_attackers(q: &dyn Query, asker: &Asker) -> bool {
    your_turn(q, asker) && combat::before_attackers_are_declared(q, asker)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        SACRIFICE_THIS,
        effects::return_first_target_to_hand,
        "Sacrifice Xiahou Dun: Return target black card from your graveyard to your hand. Activate only during your turn, before attackers are declared.",
    )
    .targets(&[target(targets::black_card_in_your_graveyard)])
    .condition(your_turn_before_attackers)],
    ..oracle::XIAHOU_DUN_THE_ONE_EYED
};
