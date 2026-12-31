use cantrip_api::*;
use cantrip_mechanics::an_opponent_controls_more_lands;
use cantrip_mechanics::{library, select, tokens, triggers};
use cantrip_oracle as oracle;

/// "A Desert card" (CR 205.3i): a card with the subtype Desert.
const DESERT_CARD: select::Selection = select::Selection::of(select::up_to(1), &[select::subtype_card(Subtype::Desert)]).called("Desert");

/// "Search your library for a Desert card, put it onto the battlefield tapped, then shuffle" (CR 701.23, 205.3i). The intervening
/// "if" is the ability's condition (CR 603.4).
fn search_for_a_desert(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_battlefield(g, item.controller, item.object, DESERT_CARD, true)?;
    Ok(())
}

/// "Create a 1/1 red, green, and white Sand Warrior creature token" (CR 111). One trigger for the whole group of land cards
/// (CR 603.2c), once each turn.
fn create_a_sand_warrior(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::SAND_WARRIOR, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            search_for_a_desert,
            "When this creature enters, if an opponent controls more lands than you, search your library for a Desert card, put it onto the battlefield tapped, then shuffle.",
        )
        .condition(an_opponent_controls_more_lands),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::land_cards_put_into_your_graveyard),
            create_a_sand_warrior,
            "Whenever one or more land cards are put into your graveyard from anywhere, create a 1/1 red, green, and white Sand Warrior creature token. This ability triggers only once each turn.",
        )
        .once_per_batch()
        .triggers_each_turn(1),
    ],
    ..oracle::SAND_SCOUT
};

pub static EXTRA: &[&CardDef] = &[&tokens::SAND_WARRIOR];
