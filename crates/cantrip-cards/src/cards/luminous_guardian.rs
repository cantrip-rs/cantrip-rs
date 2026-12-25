use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{W}"), effects::this_gets::<0, 1>, "{W}: This creature gets +0/+1 until end of turn."),
        ability(
            cost("{2}"),
            effects::this_can_block_an_additional_creature_this_turn,
            "{2}: This creature can block an additional creature this turn.",
        ),
    ],
    ..oracle::LUMINOUS_GUARDIAN
};
