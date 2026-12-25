use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

static MAY_RETURN_CREATURES: Question =
    Question::new("ReturnToHand", "return the target creatures to their owners' hands?", "", "Return them", "Leave them");

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        |g, item| effects::may_return_each_target_to_hand(g, item, &MAY_RETURN_CREATURES),
        "When this creature enters, you may return up to two target creatures to their owners' hands.",
    )
    .targets(&[targets::CREATURE.between(0, 2)])],
    ..oracle::HOVERGUARD_SWEEPERS
};
