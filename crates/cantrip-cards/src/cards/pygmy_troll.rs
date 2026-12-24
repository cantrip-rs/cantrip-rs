use cantrip_api::*;
use cantrip_mechanics::{effects, regenerate, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::BLOCKS, triggers::becomes_blocked_by_a_creature),
            effects::pump_self::<1, 1>,
            "Whenever this creature becomes blocked by a creature, this creature gets +1/+1 until end of turn.",
        ),
        ability(cost("{G}"), regenerate::this_effect, "{G}: Regenerate this creature."),
    ],
    ..oracle::PYGMY_TROLL
};
