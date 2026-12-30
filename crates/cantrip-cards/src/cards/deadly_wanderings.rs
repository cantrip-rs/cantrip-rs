use cantrip_api::*;
use cantrip_mechanics::statics::{exactly_one_creature_you_control, have_deathtouch_and_lifelink, plus_pt};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(
            Layer::Ability,
            exactly_one_creature_you_control,
            have_deathtouch_and_lifelink,
            "As long as you control exactly one creature, that creature gets +2/+0 and has deathtouch and lifelink.",
        ),
        static_ability(
            Layer::PtModify,
            exactly_one_creature_you_control,
            plus_pt::<2, 0>,
            "As long as you control exactly one creature, that creature gets +2/+0 and has deathtouch and lifelink.",
        )
        .continues(),
    ],
    ..oracle::DEADLY_WANDERINGS
};
