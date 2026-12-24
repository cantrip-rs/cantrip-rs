use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, add {R}{R}{R}." (CR 603.6a, 106.4): three red mana, added by a triggered ability that uses the stack
/// (CR 605.1b), so it is not a mana ability and it empties at the end of the step (CR 500.5).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, effects::add_mana_of_kind::<{ Mana::R as u8 }, 3>, "When this creature enters, add {R}{R}{R}.").produces_mana()],
    ..oracle::PRIEST_OF_URABRASK
};
