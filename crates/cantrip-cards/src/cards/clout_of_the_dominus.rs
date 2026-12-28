use cantrip_api::*;
use cantrip_mechanics::{attach::attached_creature_of_color, statics, targets};
use cantrip_oracle as oracle;

const BLUE: u8 = Color::Blue as u8;
const RED: u8 = Color::Red as u8;

/// Each sentence applies on its own, so a creature of both colors gets both (the ruling, 2008-08-01); each is one effect in
/// two layers (CR 613.6).
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[
        static_ability(Layer::Ability, attached_creature_of_color::<BLUE>, statics::have_shroud, "As long as enchanted creature is blue, it gets +1/+1 and has shroud."),
        static_ability(Layer::PtModify, attached_creature_of_color::<BLUE>, statics::plus_pt::<1, 1>, "As long as enchanted creature is blue, it gets +1/+1 and has shroud.")
            .continues(),
        static_ability(Layer::Ability, attached_creature_of_color::<RED>, statics::have_haste, "As long as enchanted creature is red, it gets +1/+1 and has haste."),
        static_ability(Layer::PtModify, attached_creature_of_color::<RED>, statics::plus_pt::<1, 1>, "As long as enchanted creature is red, it gets +1/+1 and has haste.")
            .continues(),
    ],
    ..oracle::CLOUT_OF_THE_DOMINUS
};
