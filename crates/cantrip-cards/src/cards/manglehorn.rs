use cantrip_api::*;
use cantrip_mechanics::replacements::{enter_tapped, opponents_enter_tapped};
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    replacements: &[opponents_enter_tapped::<{ enter_tapped::ARTIFACTS }>("enters tapped")],
    abilities: &[triggered(triggers::THIS_ENTERS, effects::may_destroy_first_target, "When this creature enters, you may destroy target artifact.")
        .targets(&[targets::ARTIFACT])],
    ..oracle::MANGLEHORN
};
