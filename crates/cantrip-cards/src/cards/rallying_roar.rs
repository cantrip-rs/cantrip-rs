use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::creatures_you_control_get_and_untap::<1, 1>),
    ..oracle::RALLYING_ROAR
};
