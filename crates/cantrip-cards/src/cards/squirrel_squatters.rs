use cantrip_api::*;
use cantrip_mechanics::{attractions, combat, tokens, triggers};
use cantrip_oracle as oracle;

/// "Create a 1/1 green Squirrel creature token that's tapped and attacking for each Attraction you've visited this turn"
/// (CR 111.1, 508.4, 701.52a): counted as the ability resolves, an Attraction visited twice counting once. The text names
/// nothing for them to attack, so their controller chooses for each.
fn squirrels(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let count = attractions::visited_this_turn(g.history(), item.controller);
    let squirrel = g.card_id(&tokens::SQUIRREL);
    combat::create_attacking_of_your_choice(g, item.controller, item.object, squirrel, count, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        attractions::THIS_CREATURE_ENTERS_OPEN_AN_ATTRACTION,
        triggered(
            triggers::THIS_ATTACKS,
            squirrels,
            "Whenever this creature attacks, create a 1/1 green Squirrel creature token that's tapped and attacking for each Attraction you've visited this turn.",
        ),
    ],
    ..oracle::SQUIRREL_SQUATTERS
};

pub static EXTRA: &[&CardDef] = &[&tokens::SQUIRREL];
