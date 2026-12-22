use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers, you_have_no_cards_in_hand};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS_OR_ATTACKS,
        effects::damage_first_target::<2>,
        "Whenever this creature enters or attacks, if you have no cards in hand, this creature deals 2 damage to any target.",
    )
    .targets(&[targets::ANY])
    .condition(you_have_no_cards_in_hand)],
    madness: Some(mana("{1}{B}{R}")),
    ..oracle::BLOODHALL_PRIEST
};
