use cantrip_api::*;
use cantrip_mechanics::rampage;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::BECAME_BLOCKED, rampage::this_becomes_blocked),
        rampage::becomes_blocked_gets_for_each_blocker::<2, 2>,
        "Whenever this creature becomes blocked, it gets +2/+2 until end of turn for each creature blocking it.",
    )],
    ..oracle::RABID_ELEPHANT
};
