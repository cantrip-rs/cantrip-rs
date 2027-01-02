use cantrip_api::*;
use cantrip_mechanics::{choose, library, select, tokens};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "SearchLibrary",
    "search your library and graveyard for a creature card?",
    "Put it onto the battlefield, then shuffle. If you don't, you search only your graveyard and must take a card that fits",
    "Search both",
    "Graveyard only",
);

/// "I, II, III \u{2014} Create a 1/1 black and green Insect creature token." (CR 111.1, 714.2c).
fn create_an_insect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::INSECT_BLACK_GREEN, 1)?;
    Ok(())
}

/// "IV \u{2014} Sacrifice any number of creatures. Search your library and/or graveyard for a creature card with mana value less
/// than or equal to the number of creatures sacrificed this way and put it onto the battlefield. If you search your library this
/// way, shuffle." (CR 608.2d, 701.21a, 701.23, 701.24): the creatures are chosen as it resolves, none included, and sacrificed
/// together; the number is the ones that really were.
fn sacrifice_and_search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let eligible: Vec<ObjectId> = g.permanents_of(you).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    let chosen = choose::any_number_of(g, you, item.object, Purpose::Sacrifice, "", eligible.clone(), eligible)?;
    let sacrificed = g.sacrifice(you, &chosen).count() as u32;
    g.end_sentence();
    let rule = Selection::new(select::up_to(1))
        .with(select::CREATURE)
        .with(select::mana_value_at_most(sacrificed))
        .called("creature");
    library::search_zone_and_or_library_onto_battlefield(g, you, item.object, &[Zone::graveyard(you)], &ASK, rule)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, create_an_insect, "I \u{2014} Create a 1/1 black and green Insect creature token."),
        chapter(2, create_an_insect, "II \u{2014} Create a 1/1 black and green Insect creature token."),
        chapter(3, create_an_insect, "III \u{2014} Create a 1/1 black and green Insect creature token."),
        chapter(
            4,
            sacrifice_and_search,
            "IV \u{2014} Sacrifice any number of creatures. Search your library and/or graveyard for a creature card with mana value less than or equal to the number of creatures sacrificed this way and put it onto the battlefield. If you search your library this way, shuffle.",
        ),
    ],
    ..oracle::THE_HUNGER_TIDE_RISES
};

pub static EXTRA: &[&CardDef] = &[&tokens::INSECT_BLACK_GREEN];
