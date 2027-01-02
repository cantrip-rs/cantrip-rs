use cantrip_api::*;
use cantrip_mechanics::library::{ask_may_search, find_to_battlefield};
use cantrip_mechanics::{attach::equipment_last_attached_to, select, tokens, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "SearchLibrary",
    "search your library for an Equipment card with mana value 3 or less?",
    "Put it onto the battlefield, then shuffle",
    "Search",
    "Don't search",
);

/// "You may search your library for an Equipment card with mana value 3 or less, put it onto the battlefield, then shuffle."
/// (CR 701.23, 202.3): a declined search shuffles nothing.
fn search_for_a_small_equipment(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if ask_may_search(g, item.controller, item.object, &ASK)? {
        find_to_battlefield(g, item.controller, item.object, select::EQUIPMENT_CARD.with(select::mana_value_at_most(3)), false)?;
    }
    Ok(())
}

/// "For each Equipment attached to him, create a 1/1 white Soldier creature token": counted as the ability resolves, those
/// attached as he last was if he has left (CR 608.2h), and the tokens made at once.
fn soldiers_for_his_equipment(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let n = equipment_last_attached_to(g, item.object).len() as u32;
    tokens::create(g, item.controller, &tokens::SOLDIER, n)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            search_for_a_small_equipment,
            "When Captain America enters, you may search your library for an Equipment card with mana value 3 or less, put it onto the battlefield, then shuffle.",
        ),
        triggered(
            triggers::THIS_ATTACKS,
            soldiers_for_his_equipment,
            "Whenever Captain America attacks, for each Equipment attached to him, create a 1/1 white Soldier creature token.",
        ),
    ],
    ..oracle::CAPTAIN_AMERICA_LIBERATOR
};

pub static EXTRA: &[&CardDef] = &[&tokens::SOLDIER];
