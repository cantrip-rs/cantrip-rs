use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, add {R}{G}." (CR 603.6a, 106.4): one red and one green mana, added by a triggered ability that uses the
/// stack (CR 605.1b), so it is not a mana ability and it empties at the end of the step (CR 500.5).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, effects::add_one_each_of_two_kinds::<{ Mana::R as u8 }, { Mana::G as u8 }>, "When this creature enters, add {R}{G}.").produces_mana()],
    ..oracle::BURNING_TREE_EMISSARY
};
