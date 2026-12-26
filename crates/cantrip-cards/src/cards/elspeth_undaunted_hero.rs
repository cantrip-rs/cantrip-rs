use cantrip_api::*;
use cantrip_mechanics::{devotion::devotion, effects, library, select, targets};
use cantrip_oracle as oracle;

static SEARCH: Question = Question::new("Search", "search your library too?", "", "Search library", "Graveyard only");

/// "−2: Search your library and/or graveyard for a card named Sunlit Hoplite and put it onto the battlefield. If you search your
/// library this way, shuffle." (CR 701.23, 701.24).
fn find_sunlit_hoplite(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let hoplite = select::cards(select::up_to(1)).with(select::named(g.card_id(&super::sunlit_hoplite::CARD)));
    library::search_zone_and_or_library_onto_battlefield(g, you, item.object, &[Zone::graveyard(you)], &SEARCH, hoplite)
}

/// "−8: Until end of turn, creatures you control gain flying and get +X/+X, where X is your devotion to white." (CR 700.5, 608.2h,
/// 611.2c): X is counted once as it resolves, white read through the words of this card's text (CR 612.2).
fn flying_and_devotion(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let white = g.words(item.object).color(Color::White);
    let x = devotion(g, item.controller, white) as i32;
    instruction(g, |g| {
        for creature in effects::pump_creatures_you_control(g, item, x, x) {
            effects::gain_until_end_of_turn(g, item.object, creature, Keyword::Flying);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(2), effects::plus_one_counter_on_each_target, "+2: Put a +1/+1 counter on each of up to two target creatures.")
            .targets(&[targets::CREATURE.between(0, 2)]),
        ability(
            loyalty(-2),
            find_sunlit_hoplite,
            "\u{2212}2: Search your library and/or graveyard for a card named Sunlit Hoplite and put it onto the battlefield. If you search your library this way, shuffle.",
        ),
        ability(
            loyalty(-8),
            flying_and_devotion,
            "\u{2212}8: Until end of turn, creatures you control gain flying and get +X/+X, where X is your devotion to white.",
        ),
    ],
    ..oracle::ELSPETH_UNDAUNTED_HERO
};
