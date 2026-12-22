use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Flying (This creature can't be blocked except by creatures with flying or reach.)",
    ],
    abilities: &[
        triggered(triggers::THIS_ATTACKS, effects::pump_self::<1, 1>, "Whenever this creature attacks, it gets +1/+1 until end of turn."),
    ],
    ..oracle::CHARGING_GRIFFIN
};
