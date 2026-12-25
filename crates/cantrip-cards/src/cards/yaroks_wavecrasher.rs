use cantrip_api::*;
use cantrip_mechanics::{effects, select, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, return another creature you control to its owner's hand." (CR 603.1, 608.2d): mandatory; the
/// creature is chosen as the ability resolves from the other creatures its controller controls, and nothing is returned with none.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        |g, item| effects::return_a_permanent_you_control_to_hand(g, item, select::another_creature_permanents(select::as_many_as_can(1))),
        "When this creature enters, return another creature you control to its owner's hand.",
    )],
    ..oracle::YAROKS_WAVECRASHER
};
