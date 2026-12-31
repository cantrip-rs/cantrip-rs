use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, lands::sub, statics, targets, umbra_armor};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::LAND_YOU_CONTROL),
    statics: &[
        static_ability(Layer::Type, attached_object, statics::also_a_creature_and_a::<{ sub(Subtype::Spirit) }>, "Enchanted land is a 4/5 green Spirit creature with vigilance and haste. It's still a land."),
        static_ability(Layer::Color, attached_object, statics::color_alone::<{ Color::Green as u8 }>, "Enchanted land is a 4/5 green Spirit creature with vigilance and haste. It's still a land.").continues(),
        static_ability(Layer::Ability, attached_object, statics::have_vigilance_and_haste, "Enchanted land is a 4/5 green Spirit creature with vigilance and haste. It's still a land.").continues(),
        static_ability(Layer::PtSet, attached_object, statics::base_pt::<4, 5>, "Enchanted land is a 4/5 green Spirit creature with vigilance and haste. It's still a land.").continues(),
    ],
    replacements: &[umbra_armor::SACRIFICED_FOR_INDESTRUCTIBLE],
    ..oracle::HARMONIOUS_EMERGENCE
};
