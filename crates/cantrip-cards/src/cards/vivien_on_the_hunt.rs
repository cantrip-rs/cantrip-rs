use cantrip_api::*;
use cantrip_mechanics::{effects, history, library, select, tokens};
use cantrip_oracle as oracle;

/// "You may sacrifice a creature. If you do, search your library for a creature card with mana value equal to 1 plus the sacrificed
/// creature's mana value, put it onto the battlefield, then shuffle." (CR 608.2c, 608.2h, 701.23): the creature's mana value as it
/// last was on the battlefield.
fn may_trade_up_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let sacrificed = effects::may_sacrifice(g, you, item.object, select::creature_permanents(select::up_to(1)))?;
    let Some(&creature) = sacrificed.objects().first() else { return Ok(()) };
    let value = history::mana_value_of_sacrificed_permanent(g, creature) + 1;
    library::find_to_battlefield(g, you, item.object, select::CREATURE_CARD.with(select::mana_value_exactly(value)), false)?;
    Ok(())
}

fn mill_five_and_take_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::mill_then_select_to_hand(g, item, 5, select::creature_cards(select::ANY_NUMBER))
}

fn create_a_rhino_warrior(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::RHINO_WARRIOR, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            loyalty(2),
            may_trade_up_a_creature,
            "+2: You may sacrifice a creature. If you do, search your library for a creature card with mana value equal to 1 plus the sacrificed creature's mana value, put it onto the battlefield, then shuffle.",
        ),
        ability(
            loyalty(1),
            mill_five_and_take_creatures,
            "+1: Mill five cards, then put any number of creature cards milled this way into your hand.",
        ),
        ability(loyalty(-1), create_a_rhino_warrior, "\u{2212}1: Create a 4/4 green Rhino Warrior creature token."),
    ],
    ..oracle::VIVIEN_ON_THE_HUNT
};

pub static EXTRA: &[&CardDef] = &[&tokens::RHINO_WARRIOR];
