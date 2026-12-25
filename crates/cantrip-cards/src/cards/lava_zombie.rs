use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            effects::return_a_creature_of_either_color_you_control::<{ Color::Black as u8 }, { Color::Red as u8 }>,
            "When this creature enters, return a black or red creature you control to its owner's hand.",
        ),
        ability(cost("{2}"), effects::this_gets::<1, 0>, "{2}: This creature gets +1/+0 until end of turn."),
    ],
    ..oracle::LAVA_ZOMBIE
};
