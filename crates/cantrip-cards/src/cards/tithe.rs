use cantrip_api::*;
use cantrip_mechanics::{lands_you_control, library, select, targets};
use cantrip_oracle as oracle;

/// "Search your library for a Plains card. If target opponent controls more lands than you, you may search your library for
/// an additional Plains card. Reveal those cards, put them into your hand, then shuffle." (CR 701.23a-b, 701.20a, 608.2b):
/// one search and one shuffle; the lands are counted as this resolves (the ruling), and a search by quality may find fewer.
/// Plains is read through this card's words (CR 612.2).
fn search_for_plains(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let more = targets::player(g, item, 0).is_some_and(|opponent| lands_you_control(g, opponent) > lands_you_control(g, you));
    let plains = g.words(item.object).subtype(Subtype::Plains);
    let rule = select::cards(select::up_to(if more { 2 } else { 1 })).with(select::subtype_card(plains)).called("Plains");
    library::find_to_hand(g, you, item.object, rule, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::OPPONENT], search_for_plains), ..oracle::TITHE };
