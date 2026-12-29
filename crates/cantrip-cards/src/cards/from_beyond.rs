use cantrip_api::*;
use cantrip_mechanics::{devoid, library, select, tokens, triggers};
use cantrip_oracle as oracle;

/// "An Eldrazi card" (CR 205.3, 612.2): one card with the Eldrazi subtype, the word read through this card's text, and none if the
/// library has none (CR 701.23b).
const ELDRAZI_CARD: select::Selection = select::Selection::of(select::up_to(1), &[select::subtype_card(Subtype::Eldrazi)]).called("Eldrazi");

/// "Search your library for an Eldrazi card, reveal it, put it into your hand, then shuffle" (CR 701.23): the card is found as the
/// search finds it, and the library is shuffled (CR 701.23a) whatever was found.
fn search_for_an_eldrazi_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_hand(g, item.controller, item.object, ELDRAZI_CARD, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            tokens::create_eldrazi_scions::<1>,
            "At the beginning of your upkeep, create a 1/1 colorless Eldrazi Scion creature token. It has \"Sacrifice this token: Add {C}.\"",
        ),
        ability(
            cost("{1}{G}").and(SACRIFICE_THIS),
            search_for_an_eldrazi_card,
            "{1}{G}, Sacrifice this enchantment: Search your library for an Eldrazi card, reveal it, put it into your hand, then shuffle.",
        ),
    ],
    ..oracle::FROM_BEYOND
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELDRAZI_SCION];
