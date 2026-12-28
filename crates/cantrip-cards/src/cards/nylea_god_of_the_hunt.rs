use cantrip_api::*;
use cantrip_mechanics::{devotion, effects, statics, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{3}{G}"), effects::target_creature_gets::<2, 2>, "{3}{G}: Target creature gets +2/+2 until end of turn.")
        .targets(&[targets::CREATURE])],
    statics: &[
        devotion::not_a_creature_below::<{ 1 << Color::Green as u8 }, 5>("As long as your devotion to green is less than five, Nylea isn't a creature."),
        static_ability(Layer::Ability, statics::other_creatures_you_control, statics::have_trample, "Other creatures you control have trample."),
    ],
    ..oracle::NYLEA_GOD_OF_THE_HUNT
};
