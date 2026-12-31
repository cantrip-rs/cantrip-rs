use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

static MODAL: ModalDef = modes(&[
    mode(effects::destroy_first_target, "Destroy target artifact.").targets(&[targets::ARTIFACT]),
    mode(effects::destroy_first_target, "Destroy target enchantment.").targets(&[targets::ENCHANTMENT]),
    mode(effects::exile_first_target, "Exile target card from a graveyard.").targets(&[targets::CARD_IN_A_GRAVEYARD]),
    mode(effects::gain_life_amount::<4>, "You gain 4 life."),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        THIS_ENTERS,
        &MODAL,
        "When this creature enters, choose one \u{2014}\n\u{2022} Destroy target artifact.\n\u{2022} Destroy target enchantment.\n\u{2022} Exile target card from a graveyard.\n\u{2022} You gain 4 life.",
    )],
    ..oracle::CLEANUP_CREW
};
