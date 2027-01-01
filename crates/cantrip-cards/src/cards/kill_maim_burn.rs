use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Choose one or more" (CR 700.2): the chosen modes are performed in the order written (CR 608.2c).
static MODAL: ModalDef = modes(&[
    mode(effects::destroy_first_target, "Destroy target artifact.").targets(&[targets::ARTIFACT]),
    mode(effects::destroy_first_target, "Destroy target creature.").targets(&[targets::CREATURE]),
    mode(effects::damage_first_target::<3>, "Kill! Maim! Burn! deals 3 damage to target player.").targets(&[targets::PLAYER]),
])
.choose(1, 3);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::KILL_MAIM_BURN };
