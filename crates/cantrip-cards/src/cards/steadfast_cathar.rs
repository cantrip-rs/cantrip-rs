use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ATTACKS, effects::pump_self::<0, 2>, "Whenever this creature attacks, it gets +0/+2 until end of turn."),
    ],
    ..oracle::STEADFAST_CATHAR
};
