use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Trample",
    ],
    abilities: &[
        triggered(triggers::THIS_ATTACKS, effects::pump_self::<3, 3>, "Whenever this creature attacks, it gets +3/+3 until end of turn."),
    ],
    ..oracle::HUNGRY_SPRIGGAN
};
