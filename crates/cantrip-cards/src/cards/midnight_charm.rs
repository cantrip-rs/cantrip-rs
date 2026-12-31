use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

static MODAL: ModalDef = modes(&[
    mode(
        |g, item| effects::damage_target_and_gain_life(g, item, 1, 1),
        "Midnight Charm deals 1 damage to target creature and you gain 1 life.",
    )
    .targets(&[targets::CREATURE]),
    mode(effects::target_creature_gets_and_gains_first_strike::<0, 0>, "Target creature gains first strike until end of turn.")
        .targets(&[targets::CREATURE]),
    mode(effects::tap_targets, "Tap target creature.").targets(&[targets::CREATURE]),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::MIDNIGHT_CHARM };
