use cantrip_api::*;
use cantrip_mechanics::{ANY_NUMBER, effects, library, select::{self, up_to}, transmute::transmute, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "SearchLibrary",
    "search your library for any number of cards with mana value 9?",
    "Reveal them and put them into your hand, then shuffle",
    "Search",
    "Don't search",
);

/// "When this creature enters, you may search your library for any number of cards that have mana value 9, reveal them, put them
/// into your hand, then shuffle" (CR 701.23, 202.3): asked first; declining skips the search and the shuffle.
fn search_for_mana_value_nine(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let player = item.controller;
    if !library::ask_may_search(g, player, item.object, &ASK)? {
        return Ok(());
    }
    let rule = select::cards(up_to(ANY_NUMBER)).with(select::mana_value_exactly(9));
    library::find_to_hand(g, player, item.object, rule, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            search_for_mana_value_nine,
            "When this creature enters, you may search your library for any number of cards that have mana value 9, reveal them, put them into your hand, then shuffle.",
        ),
        ability(
            Cost::mana(mana("{4}")),
            effects::this_loses_until_end_of_turn::<{ Keywords::of(&[Keyword::Defender]).0 }>,
            "{4}: This creature loses defender until end of turn.",
        ),
        transmute(
            mana("{1}{U}{U}"),
            "Transmute {1}{U}{U} ({1}{U}{U}, Discard this card: Search your library for a card with the same mana value as this card, reveal it, put it into your hand, then shuffle. Transmute only as a sorcery.)",
        ),
    ],
    ..oracle::GROZOTH
};
