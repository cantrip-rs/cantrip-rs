use cantrip_api::*;
use cantrip_mechanics::crew::crew;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, tokens::create_two_soldiers, "When this Vehicle enters, create two 1/1 white Soldier creature tokens."),
        crew(6, "Crew 6 (Tap any number of creatures you control with total power 6 or more: This Vehicle becomes an artifact creature until end of turn.)"),
    ],
    ..oracle::S_H_I_E_L_D_HELICARRIER
};

pub static EXTRA: &[&CardDef] = &[&tokens::SOLDIER];
