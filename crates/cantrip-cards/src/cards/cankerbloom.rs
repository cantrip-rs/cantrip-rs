use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// The mode is chosen as the ability is activated, each destroy mode with its own target (CR 700.2a, 602.2b): a destroy
/// mode with no legal target can't be chosen; proliferate targets nothing. A destroyed target is the verb's (CR 701.8a).
static MODAL: ModalDef = modes(&[
    mode(effects::destroy_first_target, "Destroy target artifact.").targets(&[targets::ARTIFACT]),
    mode(effects::destroy_first_target, "Destroy target enchantment.").targets(&[targets::ENCHANTMENT]),
    mode(effects::proliferate, "Proliferate."),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_ability(
        cost("{1}").and(SACRIFICE_THIS),
        &MODAL,
        "{1}, Sacrifice this creature: Choose one \u{2014} destroy target artifact; destroy target enchantment; or proliferate.",
    )],
    ..oracle::CANKERBLOOM
};
