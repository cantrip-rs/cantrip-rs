use cantrip_api::*;
use cantrip_mechanics::rampage;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::BECAME_BLOCKED, rampage::this_becomes_blocked),
        rampage::each_creature_blocking_this_gets::<-1, -1>,
        "Whenever this creature becomes blocked, each creature blocking it gets -1/-1 until end of turn.",
    )],
    ..oracle::PLAGUE_WIGHT
};
