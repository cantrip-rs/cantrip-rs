use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "You gain 4 life." Cascade is the keyword's own trigger.
pub static CARD: CardDef = CardDef {
    abilities: &[triggers::CASCADE],
    spell: spell(&[], effects::gain_life_amount::<4>),
    ..oracle::CAPTURED_SUNLIGHT
};
