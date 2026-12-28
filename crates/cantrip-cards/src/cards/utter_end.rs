use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Exile target nonland permanent." (CR 701.13a)
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONLAND_PERMANENT], effects::exile_first_target),
    ..oracle::UTTER_END
};
