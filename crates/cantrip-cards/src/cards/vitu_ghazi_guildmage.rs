use cantrip_api::*;
use cantrip_mechanics::{populate, tokens};
use cantrip_oracle as oracle;

/// "Create a 3/3 green Centaur creature token" (CR 111.1): the token is made, and it is not a copy of anything.
fn create_centaur(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::GREEN_CENTAUR, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{4}{G}{W}"), create_centaur, "{4}{G}{W}: Create a 3/3 green Centaur creature token."),
        ability(cost("{2}{G}{W}"), populate::populate, "{2}{G}{W}: Populate. (Create a token that's a copy of a creature token you control.)"),
    ],
    ..oracle::VITU_GHAZI_GUILDMAGE
};

pub static EXTRA: &[&CardDef] = &[&tokens::GREEN_CENTAUR];
