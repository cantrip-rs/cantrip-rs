use cantrip_api::*;
use cantrip_mechanics::{combat, effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        effects::return_this_and_first_target_to_hand,
        "{T}: Return this creature and another target creature to their owners' hands. Activate only during your turn, before attackers are declared.",
    )
    .targets(&[targets::OTHER_CREATURE])
    .condition(combat::during_your_turn_before_attackers)],
    ..oracle::COASTAL_WIZARD
};
