use cantrip_api::*;
use cantrip_mechanics::{library, select, targets};
use cantrip_oracle as oracle;

/// "Search your library for an artifact card with mana value 1 or less, reveal it, put it into your hand, then shuffle." (CR 701.23,
/// 202.3): fewer may be found, or none, and the library is shuffled either way (CR 701.23b).
fn search_for_an_artifact_with_mana_value_1_or_less(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = select::ARTIFACT_CARD.with(select::mana_value_at_most(1));
    library::find_to_hand(g, item.controller, item.object, rule, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{U}").and(discard(1, targets::filters::artifact)),
        search_for_an_artifact_with_mana_value_1_or_less,
        "{U}, Discard an artifact card: Search your library for an artifact card with mana value 1 or less, reveal it, put it into your hand, then shuffle.",
    )],
    ..oracle::ARTIFICERS_INTUITION
};
