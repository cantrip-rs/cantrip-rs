use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Choose one or more" (CR 700.2): each chosen mode has its own target, chosen as the spell is cast (CR 700.2c, 601.2c) -
/// one permanent may be the target of two modes it fits (CR 115.3 allows it for different instances of "target"). The chosen
/// modes are done in the order printed, one after another (CR 608.2c): each "Destroy target [thing]." is the verb's alone
/// (CR 701.8a) and nothing is done for a mode whose target is no longer legal (CR 608.2b), the others still are.
static MODAL: ModalDef = modes(&[
    mode(effects::destroy_first_target, "Destroy target artifact.").targets(&[targets::ARTIFACT]),
    mode(effects::destroy_first_target, "Destroy target creature.").targets(&[targets::CREATURE]),
    mode(effects::destroy_first_target, "Destroy target enchantment.").targets(&[targets::ENCHANTMENT]),
    mode(effects::destroy_first_target, "Destroy target land.").targets(&[targets::LAND]),
    mode(effects::destroy_first_target, "Destroy target planeswalker.").targets(&[targets::PLANESWALKER]),
])
.choose(1, 5);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::CASUALTIES_OF_WAR };
