use cantrip_api::*;
use cantrip_mechanics::{an_opponent_controls_more_lands, library, select};
use cantrip_oracle as oracle;

/// "If an opponent controls more lands than you, search your library for up to three Plains cards, reveal them, put them into
/// your hand, then shuffle." (CR 608.2c, 701.23, 701.20a): the lands are compared as this resolves; otherwise nothing at all,
/// no search and no shuffle. Plains is read through this card's words (CR 612.2), so any card with that land type.
fn search_if_behind_on_lands(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    if !an_opponent_controls_more_lands(g, &g.item_asker(item, you)) {
        return Ok(());
    }
    let rule = select::cards(select::up_to(3)).with(select::subtype_card(Subtype::Plains)).called("Plains");
    library::find_to_hand(g, you, item.object, rule, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], search_if_behind_on_lands), ..oracle::GIFT_OF_ESTATES };
