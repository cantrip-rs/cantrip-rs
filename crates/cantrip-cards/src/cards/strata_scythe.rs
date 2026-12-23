use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::{library, select, triggers};
use cantrip_oracle as oracle;

/// "Search your library for a land card, exile it, then shuffle" (CR 701.23, 607.2a): the land is exiled with this Equipment,
/// for its static ability to count the lands with its name.
fn search_for_a_land_to_exile(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let player = item.controller;
    let found = library::search(g, player, player, item.object, SearchDestination::Exile, select::LAND_CARD)?;
    g.exile_with(&found, g.linked(item), false);
    g.shuffle(player);
    Ok(())
}

/// "+1/+1 for each land on the battlefield with the same name as the exiled card" (CR 201.2a, 613.4c): any player's lands (the
/// ruling), each with one of the names of a card exiled with this Equipment. With two cards exiled, a land with either one's name
/// counts (CR 607.3), once.
fn plus_one_for_each_land_named_as_exiled(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let exiled = view.exiled_with(view.linked_to(source));
    let names: Vec<_> = exiled.iter().flat_map(|&card| library::object_names_in_layers(view, card)).collect();
    let is_named_so = |id: ObjectId| library::object_names_in_layers(view, id).iter().any(|name| names.contains(name));
    let lands = view.state().battlefield().iter().filter(|&&id| view.chars(id).is(CardType::Land) && is_named_so(id)).count() as i32;
    chars.power = chars.power.map(|v| v + lands);
    chars.toughness = chars.toughness.map(|v| v + lands);
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, search_for_a_land_to_exile, "Imprint \u{2014} When this Equipment enters, search your library for a land card, exile it, then shuffle."),
        equip(mana("{3}"), "Equip {3}"),
    ],
    statics: &[static_ability(
        Layer::PtModify,
        attached_object,
        plus_one_for_each_land_named_as_exiled,
        "Equipped creature gets +1/+1 for each land on the battlefield with the same name as the exiled card.",
    )],
    ..oracle::STRATA_SCYTHE
};
