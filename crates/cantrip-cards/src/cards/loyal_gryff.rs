use cantrip_api::*;
use cantrip_mechanics::{effects, select, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, you may return another creature you control to its owner's hand." (CR 603.1, 608.2d): the
/// creature is chosen as the ability resolves, up to one of the other creatures its controller controls; none chosen returns nothing.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        |g, item| effects::return_a_permanent_you_control_to_hand(g, item, select::another_creature_permanents(select::up_to(1))),
        "When this creature enters, you may return another creature you control to its owner's hand.",
    )],
    ..oracle::LOYAL_GRYFF
};
