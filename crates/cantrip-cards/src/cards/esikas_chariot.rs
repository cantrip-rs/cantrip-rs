use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_mechanics::{crew::crew, tokens::{self, CAT_GREEN}, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Create two 2/2 green Cat creature tokens", together.
fn two_cats(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &CAT_GREEN, 2)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, two_cats, "When Esika's Chariot enters, create two 2/2 green Cat creature tokens."),
        triggered(cantrip_mechanics::triggers::THIS_ATTACKS, cantrip_mechanics::copy::create_token_copy_of_target, "Whenever Esika's Chariot attacks, create a token that's a copy of target token you control.")
            .targets(&[targets::TOKEN_YOU_CONTROL]),
        crew(4, "Crew 4 (Tap any number of creatures you control with total power 4 or more: This Vehicle becomes an artifact creature until end of turn.)"),
    ],
    ..oracle::ESIKAS_CHARIOT
};

pub static EXTRA: &[&CardDef] = &[&CAT_GREEN];
