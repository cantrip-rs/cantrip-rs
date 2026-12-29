use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Choose one - Destroy target artifact. / Destroy target enchantment. / Destroy target artifact and target enchantment."
/// (CR 700.2, 701.8a, 115.3): the third mode's two targets are separate instances of "target", so an artifact enchantment may
/// be both; the targets still legal are destroyed together (CR 608.2b).
static MODAL: ModalDef = modes(&[
    mode(effects::destroy_first_target, "Destroy target artifact.").targets(&[targets::ARTIFACT]),
    mode(effects::destroy_first_target, "Destroy target enchantment.").targets(&[targets::ENCHANTMENT]),
    mode(effects::destroy_each_target, "Destroy target artifact and target enchantment.").targets(&[targets::ARTIFACT, targets::ENCHANTMENT]),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::HULL_BREACH };
