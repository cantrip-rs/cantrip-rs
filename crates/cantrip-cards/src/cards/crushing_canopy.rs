use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Choose one — Destroy target creature with flying. / Destroy target enchantment." (CR 700.2, 115.1, 701.8a): one mode is chosen as
/// the spell is cast, and its target is chosen then.
static MODAL: ModalDef = modes(&[
    mode(effects::destroy_first_target, "Destroy target creature with flying.").targets(&[targets::CREATURE_WITH_FLYING]),
    mode(effects::destroy_first_target, "Destroy target enchantment.").targets(&[targets::ENCHANTMENT]),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::CRUSHING_CANOPY };
