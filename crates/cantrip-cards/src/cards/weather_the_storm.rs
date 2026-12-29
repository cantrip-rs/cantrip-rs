use cantrip_api::*;
use cantrip_mechanics::{effects, storm};
use cantrip_oracle as oracle;

/// "You gain 3 life." (CR 119.3): each copy from storm gains the same life (CR 702.40a).
pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::gain_life_amount::<3>),
    abilities: &[storm::trigger("Storm (When you cast this spell, copy it for each spell cast before it this turn.)")],
    ..oracle::WEATHER_THE_STORM
};
