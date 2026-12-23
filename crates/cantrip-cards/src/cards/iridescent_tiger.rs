use cantrip_api::*;
use cantrip_mechanics::mana;
use cantrip_mechanics::triggers::{if_you_cast_it, THIS_ENTERS};
use cantrip_oracle as oracle;

/// The mana comes from a triggered ability that no mana ability caused, so it is not a mana ability (CR 605.1b): it uses the stack
/// and can be responded to. It triggers only if the Tiger was cast, from any zone (CR 603.4).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, mana::add_one_of_each_color, "When this creature enters, if you cast it, add {W}{U}{B}{R}{G}.").condition(if_you_cast_it)],
    ..oracle::IRIDESCENT_TIGER
};
