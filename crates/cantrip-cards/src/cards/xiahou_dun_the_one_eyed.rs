use cantrip_api::*;
use cantrip_mechanics::{combat, effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        SACRIFICE_THIS,
        effects::return_first_target_to_hand,
        "Sacrifice Xiahou Dun: Return target black card from your graveyard to your hand. Activate only during your turn, before attackers are declared.",
    )
    .targets(&[target(targets::black_card_in_your_graveyard)])
    .condition(combat::during_your_turn_before_attackers)],
    ..oracle::XIAHOU_DUN_THE_ONE_EYED
};
