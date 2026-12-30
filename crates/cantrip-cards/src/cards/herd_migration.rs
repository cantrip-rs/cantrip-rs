use cantrip_api::*;
use cantrip_mechanics::{domain, effects, lands, tokens};
use cantrip_oracle as oracle;

/// "Domain \u{2014} Create a 3/3 green Beast creature token for each basic land type among lands you control." (CR 111.1, 305.6): the count is
/// made as the spell resolves, for its controller.
fn create_a_beast_per_type(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let n = domain::count(g, item.controller) as u32;
    tokens::create(g, item.controller, &tokens::BEAST_3_3, n)?;
    Ok(())
}

/// "Search your library for a basic land card, reveal it, put it into your hand, then shuffle. You gain 3 life." (CR 701.23, 119.3), activated from the
/// hand. The ability is not cycling: discarding the card for it does not cycle it (CR 702.29).
fn search_a_basic_land_to_hand_and_gain_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    lands::search_basic_land_to_hand(g, item.controller, item.object)?;
    g.end_sentence();
    effects::gain_life(g, item, 3)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], create_a_beast_per_type),
    abilities: &[ability(
        cost("{1}{G}").and(DISCARD_THIS),
        search_a_basic_land_to_hand_and_gain_three,
        "{1}{G}, Discard this card: Search your library for a basic land card, reveal it, put it into your hand, then shuffle. You gain 3 life.",
    )
    .from(ZoneKind::Hand)],
    ..oracle::HERD_MIGRATION
};
