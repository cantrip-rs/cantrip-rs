use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Choose one —" (CR 700.2): one mode, its own target (CR 700.2c).
static MODAL: ModalDef = modes(&[
    mode(effects::damage_first_target::<6>, "Shatter the Source deals 6 damage to target creature, planeswalker, or battle.")
        .targets(&[targets::CREATURE_PLANESWALKER_OR_BATTLE]),
    mode(effects::destroy_first_target, "Destroy target artifact.").targets(&[targets::ARTIFACT]),
])
.choose(1, 1);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::SHATTER_THE_SOURCE };
