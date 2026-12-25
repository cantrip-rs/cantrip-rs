use cantrip_api::*;
use cantrip_mechanics::{effects, select, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// Natural Shelter is a flavor word (CR 207.2d). "You may return another permanent you control" (CR 608.2d): the permanent is chosen as
/// the ability resolves, up to one of the others its controller controls; none chosen returns nothing.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        |g, item| effects::return_a_permanent_you_control_to_hand(g, item, select::another_permanents(select::up_to(1))),
        "Natural Shelter \u{2014} When this creature enters, you may return another permanent you control to its owner's hand.",
    )],
    ..oracle::RESCUER_CHWINGA
};
