use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "You gain 7 life." (CR 119.3)
pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::gain_life_amount::<7>),
    ..oracle::ANGELS_MERCY
};
