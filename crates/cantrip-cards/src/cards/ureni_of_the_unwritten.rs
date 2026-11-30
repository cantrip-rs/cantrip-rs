use cantrip_api::*;
use cantrip_mechanics::{library, select, triggers};
use cantrip_oracle as oracle;

/// "A Dragon creature card" (CR 205.3, 612.2): a creature card with the creature type Dragon, read through Ureni's own words.
const DRAGON_CREATURE_CARD: select::Selection =
    select::Selection::of(select::up_to(1), &[select::CREATURE, select::subtype_card(Subtype::Dragon)]).called("Dragon creature");

/// "Look at the top eight cards of your library. You may put a Dragon creature card from among them onto the battlefield. Put the
/// rest on the bottom of your library in a random order." (CR 608.2c, 401.4): the eight cards are looked at (a smaller library shows
/// what it has, CR 609.3), one Dragon creature card may be chosen to enter, and the others still in the library go to the bottom.
fn look_for_a_dragon(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::look_at_top_onto_battlefield_select(g, item.controller, item.object, 8, DRAGON_CREATURE_CARD, false, library::Rest::BottomRandom)?;
    Ok(())
}

// Flying and trample are the core's, read from the card's JSON.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS_OR_ATTACKS,
        look_for_a_dragon,
        "Whenever Ureni enters or attacks, look at the top eight cards of your library. You may put a Dragon creature card from among them onto the battlefield. Put the rest on the bottom of your library in a random order.",
    )],
    ..oracle::URENI_OF_THE_UNWRITTEN
};
