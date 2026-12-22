use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Cascade. Creatures you control get +1/+0 until end of turn" (CR 611.2a): the spell's effect pumps each creature its
/// controller has as it resolves, after cascade has resolved above it.
pub static CARD: CardDef = CardDef {
    abilities: &[triggers::CASCADE],
    spell: spell(&[], effects::creatures_you_control_get::<1, 0>),
    ..oracle::VIOLENT_OUTBURST
};
