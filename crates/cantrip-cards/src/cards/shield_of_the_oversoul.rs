use cantrip_api::*;
use cantrip_mechanics::{attach::attached_creature_of_color, statics, targets};
use cantrip_oracle as oracle;

const GREEN: u8 = Color::Green as u8;
const WHITE: u8 = Color::White as u8;

/// Each sentence applies on its own, so a creature of both colors gets both (the ruling, 2008-05-01); each is one effect in
/// two layers (CR 613.6).
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[
        static_ability(Layer::Ability, attached_creature_of_color::<GREEN>, statics::have_indestructible, "As long as enchanted creature is green, it gets +1/+1 and has indestructible."),
        static_ability(Layer::PtModify, attached_creature_of_color::<GREEN>, statics::plus_pt::<1, 1>, "As long as enchanted creature is green, it gets +1/+1 and has indestructible.")
            .continues(),
        static_ability(Layer::Ability, attached_creature_of_color::<WHITE>, statics::have_flying, "As long as enchanted creature is white, it gets +1/+1 and has flying."),
        static_ability(Layer::PtModify, attached_creature_of_color::<WHITE>, statics::plus_pt::<1, 1>, "As long as enchanted creature is white, it gets +1/+1 and has flying.")
            .continues(),
    ],
    ..oracle::SHIELD_OF_THE_OVERSOUL
};
