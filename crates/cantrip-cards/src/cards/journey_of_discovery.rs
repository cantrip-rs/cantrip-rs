use cantrip_api::*;
use cantrip_mechanics::{entwine, library, select};
use cantrip_oracle as oracle;

/// "Search your library for up to two basic land cards, reveal them, put them into your hand, then shuffle." (CR 701.23,
/// 701.23b): up to two basic lands are found, so the search may find fewer, or none; the library is shuffled either way.
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = select::Selection::new(select::up_to(2))
        .with(select::BASIC_LAND)
        .called("basic land card");
    library::find_to_hand(g, item.controller, item.object, rule, true)?;
    Ok(())
}

/// "You may play up to two additional lands this turn." (CR 305.2): the permission lasts until end of turn and adds to any
/// other effect that does the same (the ruling).
fn extra_lands(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.additional_land_plays(item, 2);
    Ok(())
}

/// Each mode is a separate instruction with no target (CR 700.2). Entwined, the search happens first, then the extra land
/// plays (CR 702.42b, 608.2c).
static MODAL: ModalDef = entwine::modal(&[
    mode(search, "Search your library for up to two basic land cards, reveal them, put them into your hand, then shuffle."),
    mode(extra_lands, "You may play up to two additional lands this turn."),
]);

/// "Entwine {2}{G}" (CR 702.42a).
pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    optional_cost: Some(entwine::cost(cost("{2}{G}"))),
    labels: &["Cast without entwine (choose one)", "Entwine {2}{G} (choose both)"],
    ..oracle::JOURNEY_OF_DISCOVERY
};
