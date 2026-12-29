use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Choose one or both" (CR 700.2): each mode has its own target (CR 700.2c), which may be the same artifact enchantment, and
/// the modes are carried out in the order printed (CR 608.2c). One target illegal leaves the other (the ruling, CR 608.2b).
static MODAL: ModalDef = modes(&[
    mode(effects::exile_first_target, "Exile target artifact.").targets(&[targets::ARTIFACT]),
    mode(effects::exile_first_target, "Exile target enchantment.").targets(&[targets::ENCHANTMENT]),
])
.choose(1, 2);

pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    ..oracle::CRUSH_CONTRABAND
};
