use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

static MODAL: ModalDef = modes(&[
    mode(effects::destroy_first_target, "Executioner Round \u{2014} Destroy target creature.").targets(&[targets::CREATURE]),
    mode(effects::creatures_target_player_controls_get::<0, -2, -2>, "Hyperfrag Round \u{2014} Creatures target player controls get -2/-2 until end of turn.")
        .targets(&[targets::PLAYER]),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        THIS_ENTERS,
        &MODAL,
        "When this creature enters, choose one \u{2014}\n\u{2022} Executioner Round \u{2014} Destroy target creature.\n\u{2022} Hyperfrag Round \u{2014} Creatures target player controls get -2/-2 until end of turn.",
    )],
    ..oracle::PRIMARIS_ELIMINATOR
};
