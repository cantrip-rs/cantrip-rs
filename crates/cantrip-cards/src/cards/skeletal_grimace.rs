use cantrip_api::*;
use cantrip_mechanics::{attach, regenerate, statics, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::PtModify, attach::attached_object, statics::plus_pt::<1, 1>, "Enchanted creature gets +1/+1."),
        static_ability(
            Layer::Ability,
            attach::attached_object,
            statics::grant_delayed_ability,
            "Enchanted creature has \"{B}: Regenerate this creature.\"",
        ),
    ],
    delayed: &[ability(cost("{B}"), regenerate::this_effect, "{B}: Regenerate this creature.")],
    enchant: Some(targets::CREATURE),
    ..oracle::SKELETAL_GRIMACE
};
