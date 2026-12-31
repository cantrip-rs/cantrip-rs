use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets};
use cantrip_oracle as oracle;

static MODAL: ModalDef = modes(&[
    mode(effects::target_creature_gets_and_gains_first_strike::<0, 0>, "Target creature gains first strike until end of turn.")
        .targets(&[targets::CREATURE]),
    mode(effects::target_player_gains::<2>, "Target player gains 2 life.").targets(&[targets::PLAYER]),
    mode(effects::destroy_first_target, "Destroy target Aura.")
        .targets(&[target(targets::permanent_of_subtype::<{ lands::sub(Subtype::Aura) }>)]),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::HOPE_CHARM };
