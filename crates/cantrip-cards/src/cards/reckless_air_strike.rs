use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

static MODAL: ModalDef = modes(&[
    mode(effects::damage_first_target::<3>, "Reckless Air Strike deals 3 damage to target creature with flying.")
        .targets(&[targets::CREATURE_WITH_FLYING]),
    mode(effects::destroy_first_target, "Destroy target artifact.").targets(&[targets::ARTIFACT]),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::RECKLESS_AIR_STRIKE };
