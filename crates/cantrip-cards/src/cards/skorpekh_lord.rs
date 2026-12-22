use cantrip_api::*;
use cantrip_mechanics::statics::{have_menace, other_artifact_creatures_you_control, plus_pt};
use cantrip_mechanics::unearth;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[unearth::ability(mana("{2}{B}"), "Unearth {2}{B}")],
    statics: &[
        static_ability(
            Layer::Ability,
            other_artifact_creatures_you_control,
            have_menace,
            "Command Protocols \u{2014} Other artifact creatures you control get +1/+0 and have menace.",
        ),
        static_ability(
            Layer::PtModify,
            other_artifact_creatures_you_control,
            plus_pt::<1, 0>,
            "Command Protocols \u{2014} Other artifact creatures you control get +1/+0 and have menace.",
        )
        .continues(),
    ],
    delayed: &[unearth::EXILE],
    ..oracle::SKORPEKH_LORD
};
