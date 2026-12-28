use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_oracle as oracle;

/// "Search your library for a basic land card, reveal it, put it into your hand, then shuffle. If this spell was kicked, search your
/// library for two basic land cards instead of one." (CR 701.23, 702.33d): whether it was kicked is read off the spell as it resolves
/// (CR 608.2h). Either way fewer may be found than are sought (CR 701.23b).
fn search_one_basic_land_or_two_if_kicked(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if item.kicked > 0 {
        return lands::search_up_to_basic_lands_to_hand::<2>(g, item);
    }
    lands::search_basic_land_to_hand(g, item.controller, item.object)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{3}")),
    spell: spell(&[], search_one_basic_land_or_two_if_kicked),
    ..oracle::RECLAIM_THE_WASTES
};
