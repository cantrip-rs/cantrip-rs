use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::BLOCKS, triggers::becomes_blocked_by_a_creature),
        effects::pump_self::<2, 2>,
        "Whenever this creature becomes blocked by a creature, this creature gets +2/+2 until end of turn.",
    )],
    ..oracle::VIASHINO_WEAPONSMITH
};
