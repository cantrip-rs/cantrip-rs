use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_TRANSFORMS, you_have_delirium};
use cantrip_oracle as oracle;

/// The back face, Demon-Possessed Witch: "When this creature transforms into Demon-Possessed Witch, you may destroy target
/// creature." (CR 603.2, 701.8a). The target is chosen as the trigger goes on the stack, and the "may" is asked as it resolves
/// (CR 603.3d, 608.2d).
pub static BACK: CardDef = CardDef {
    abilities: &[triggered(THIS_TRANSFORMS, effects::may_destroy_first_target, "When this creature transforms into Demon-Possessed Witch, you may destroy target creature.")
        .targets(&[targets::CREATURE])],
    ..oracle::DEMON_POSSESSED_WITCH
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "Delirium — {2}{B}: Transform this creature. Activate only if there are four or more card types among cards in your
        // graveyard." (CR 602.5b: the restriction is checked on activation).
        ability(cost("{2}{B}"), effects::transform_self, "Delirium \u{2014} {2}{B}: Transform this creature. Activate only if there are four or more card types among cards in your graveyard.")
            .condition(you_have_delirium),
    ],
    back: Some(&BACK),
    ..oracle::KINDLY_STRANGER
};
