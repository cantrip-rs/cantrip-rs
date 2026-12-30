use cantrip_api::*;
use cantrip_mechanics::{attach, regenerate, statics, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::PtModify, attach::attached_object, statics::plus_pt::<2, 2>, "Enchanted creature gets +2/+2."),
        static_ability(
            Layer::Ability,
            attach::attached_object,
            statics::grant_delayed_ability,
            "Enchanted creature has \"{1}{G}: Regenerate this creature.\"",
        ),
    ],
    delayed: &[ability(cost("{1}{G}"), regenerate::this_effect, "{1}{G}: Regenerate this creature.")],
    enchant: Some(targets::CREATURE),
    ..oracle::SAVAGE_SILHOUETTE
};
