use cantrip_api::*;
use cantrip_mechanics::{effects, lands, regenerate, targets, tokens};
use cantrip_oracle as oracle;

/// "Target Beast" is any permanent with that type, a creature or not (CR 109.2).
static MODAL: ModalDef = modes(&[
    mode(tokens::create_insects::<1>, "Create a 1/1 green Insect creature token."),
    mode(effects::target_creature_gets_and_gains_trample::<1, 1>, "Target creature gets +1/+1 and gains trample until end of turn.")
        .targets(&[targets::CREATURE]),
    mode(regenerate::target_effect, "Regenerate target Beast.")
        .targets(&[target(targets::permanent_of_subtype::<{ lands::sub(Subtype::Beast) }>)]),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::VITALITY_CHARM };
