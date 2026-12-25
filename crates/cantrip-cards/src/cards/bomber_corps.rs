use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature and at least two other creatures attack, this creature deals 1 damage to any target" (CR 508.1, 603.2).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKERS_DECLARED, triggers::this_and_at_least_two_others_attack),
        effects::damage_first_target::<1>,
        "Whenever this creature and at least two other creatures attack, this creature deals 1 damage to any target.",
    )
    .targets(&[targets::ANY])],
    ..oracle::BOMBER_CORPS
};
