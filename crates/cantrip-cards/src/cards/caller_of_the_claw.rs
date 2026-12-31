use cantrip_api::*;
use cantrip_mechanics::{history, tokens::{self, BEAR}, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, create a 2/2 green Bear creature token for each nontoken creature put into your graveyard from the
/// battlefield this turn." (CR 111.1, 608.2h): counted as the trigger resolves, whoever controlled them and wherever the cards are now.
fn create_a_bear_for_each_nontoken_creature_put_into_your_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let died = history::creatures_put_into_graveyard_this_turn(g, item.controller, true);
    tokens::create(g, item.controller, &BEAR, died)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        create_a_bear_for_each_nontoken_creature_put_into_your_graveyard,
        "When this creature enters, create a 2/2 green Bear creature token for each nontoken creature put into your graveyard from the battlefield this turn.",
    )],
    keywords: Keywords::of(&[Keyword::Flash]),
    ..oracle::CALLER_OF_THE_CLAW
};

pub static EXTRA: &[&CardDef] = &[&BEAR];
