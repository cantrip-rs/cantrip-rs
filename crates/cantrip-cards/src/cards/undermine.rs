use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Counter target spell. Its controller loses 3 life." (CR 119.3, 701.6)
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::SPELL], effects::counter_first_target_then_its_controller_loses_life::<3>),
    ..oracle::UNDERMINE
};
