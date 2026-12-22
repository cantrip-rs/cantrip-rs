use cantrip_api::*;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// The Adventure (CR 716), Bring Back: "Create two 1/1 white Human creature tokens."
pub static BRING_BACK: CardDef = CardDef {
    spell: spell(&[], |g, item| tokens::create(g, item.controller, &tokens::HUMAN, 2).map(|_| ())),
    ..oracle::BRING_BACK
};

/// "{T}: Creatures you control get +1/+1 until end of turn."
pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, effects::creatures_you_control_get::<1, 1>, "{T}: Creatures you control get +1/+1 until end of turn.")],
    adventure: Some(&BRING_BACK),
    ..oracle::OAKHAME_RANGER
};

pub static EXTRA: &[&CardDef] = &[&BRING_BACK, &tokens::HUMAN];
