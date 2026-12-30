use cantrip_api::*;
use cantrip_mechanics::{attach, regenerate, statics, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::PtModify, attach::attached_object, statics::plus_pt::<2, 0>, "Enchanted creature gets +2/+0."),
        static_ability(
            Layer::Ability,
            attach::attached_object,
            statics::grant_delayed_ability,
            "Enchanted creature has \"{2}{B}: Regenerate this creature.\"",
        ),
    ],
    delayed: &[ability(cost("{2}{B}"), regenerate::this_effect, "{2}{B}: Regenerate this creature.")],
    enchant: Some(targets::CREATURE),
    ..oracle::MOLTING_SNAKESKIN
};
