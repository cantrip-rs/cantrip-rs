use cantrip_api::*;
use cantrip_mechanics::{kicker, lands, library, select, targets};
use cantrip_oracle as oracle;

/// "Search your library for a basic land card, put that card onto the battlefield, then shuffle. If this spell was kicked, instead
/// search your library for up to two basic land cards, put them onto the battlefield, then shuffle." (CR 701.23, 702.33d): one
/// search either way, the lands untapped; fewer may be found, or none (CR 701.23b).
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if item.kicked > 0 {
        library::find_to_battlefield(g, item.controller, item.object, select::basic_land_cards(select::up_to(2)), false)?;
        Ok(())
    } else {
        lands::search_basic_land_to_battlefield(g, item.controller, item.object, false)
    }
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], search),
    // "Kicker - Sacrifice a creature." (CR 702.33a, 601.2b, 601.2h, 701.21a): paid with the other costs.
    optional_cost: Some(kicker::non_mana(sacrifice(1, targets::filters::creature))),
    labels: &["Cast without kicking", "Kicker\u{2014}Sacrifice a creature"],
    ..oracle::PRIMAL_GROWTH
};
