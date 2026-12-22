use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Choose one — Destroy target artifact; or target creature gets +3/+2 and gains trample until end of turn." (CR 700.2a:
/// one mode is chosen as the spell is cast; CR 608.2b: a mode whose target is gone does nothing).
static MODAL: ModalDef = modes(&[
    mode(effects::destroy_first_target, "Destroy target artifact.").targets(&[targets::ARTIFACT]),
    mode(effects::target_creature_gets_and_gains_trample::<3, 2>, "Target creature gets +3/+2 and gains trample until end of turn.")
        .targets(&[targets::CREATURE]),
]);

pub static CARD: CardDef = CardDef {
    // Split second (CR 702.61a): while it is on the stack, players can't cast spells or activate abilities that aren't mana
    // abilities; the core enforces it.
    keywords: Keywords::of(&[Keyword::SplitSecond]),
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    ..oracle::SIEGE_SMASH
};
