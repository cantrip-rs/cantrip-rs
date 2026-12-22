use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::undying;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{B}"), effects::this_gets::<1, 1>, "{B}: This creature gets +1/+1 until end of turn."),
        undying::trigger("Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the battlefield under its owner's control with a +1/+1 counter on it.)"),
    ],
    ..oracle::EVERNIGHT_SHADE
};
