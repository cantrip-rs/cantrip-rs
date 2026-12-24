use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "When this creature dies, add {C}{C}{C}." (CR 700.4, 106.4): three colorless mana, added by a triggered ability that uses the
/// stack (CR 605.1b), so it is not a mana ability and it empties at the end of the step (CR 500.5).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_DIES, effects::add_colorless::<3>, "When this creature dies, add {C}{C}{C}.").produces_mana()],
    ..oracle::CATHODION
};
