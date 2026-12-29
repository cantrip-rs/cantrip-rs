use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets};
use cantrip_oracle as oracle;

/// "Choose one —" (CR 700.2): one mode, its target chosen as the spell is cast (CR 601.2c). "Target Vampire" says no other type, so any
/// Vampire permanent is one, a kindred one that is no creature included (CR 109.2, 308.2).
static MODAL: ModalDef = modes(&[
    mode(effects::destroy_first_target, "Destroy target Vampire.")
        .targets(&[target(targets::permanent_of_subtype::<{ lands::sub(Subtype::Vampire) }>)]),
    mode(effects::destroy_first_target, "Destroy target enchantment.").targets(&[targets::ENCHANTMENT]),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::CLEANSING_RAY };
