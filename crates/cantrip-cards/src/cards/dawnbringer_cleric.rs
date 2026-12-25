use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// Choose one as it enters (CR 603.3c, 700.2b): gain 2 life; destroy target enchantment (CR 701.8); or exile target card from a
/// graveyard (CR 701.13).
static MODAL: ModalDef = modes(&[
    mode(effects::gain_life_amount::<2>, "Cure Wounds \u{2014} You gain 2 life."),
    mode(effects::destroy_first_target, "Dispel Magic \u{2014} Destroy target enchantment.").targets(&[targets::ENCHANTMENT]),
    mode(effects::exile_targets, "Gentle Repose \u{2014} Exile target card from a graveyard.").targets(&[targets::CARD_IN_A_GRAVEYARD]),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(THIS_ENTERS, &MODAL, "When this creature enters, choose one \u{2014}\n\u{2022} Cure Wounds \u{2014} You gain 2 life.\n\u{2022} Dispel Magic \u{2014} Destroy target enchantment.\n\u{2022} Gentle Repose \u{2014} Exile target card from a graveyard.")],
    ..oracle::DAWNBRINGER_CLERIC
};
