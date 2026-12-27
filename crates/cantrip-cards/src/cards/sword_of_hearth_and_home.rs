use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::{library, protection, select, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "Equipped creature ... has protection from green and from white." (CR 702.16, layer 6): the first part of the one effect
/// the +2/+2 continues (CR 613.6).
fn protection_from_green_and_white(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    protection::from_color::<{ Color::Green as u8 }>(view, source, chars);
    protection::from_color::<{ Color::White as u8 }>(view, source, chars);
}

/// "Exile up to one target creature you own, then search your library for a basic land card. Put both cards onto the
/// battlefield under your control, then shuffle." (CR 701.23, 400.7, 608.2c): the creature card in exile and the land enter
/// at the same time (the ruling), every card of a merged creature among them (CR 731.3c). A token, or a creature that didn't get to exile, doesn't come back; the search and the
/// shuffle happen all the same.
fn exile_then_fetch_and_put_both_onto_the_battlefield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let creature = targets::object(g, item, 0);
    let exiled = g.exile_all(creature.as_slice());
    let land = library::search(g, you, you, item.object, SearchDestination::Battlefield, select::BASIC_LAND_CARD)?;
    let entering: Vec<(ObjectId, PlayerId)> = exiled
        .into_iter()
        .filter(|&card| g.obj(card).zone.is(ZoneKind::Exile) && !g.obj(card).token)
        .chain(land)
        .map(|card| (card, you))
        .collect();
    g.put_all_onto_battlefield(&entering)?;
    g.end_sentence();
    g.shuffle(you);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::EQUIPPED_CREATURE_DEALS_COMBAT_DAMAGE_TO_PLAYER,
            exile_then_fetch_and_put_both_onto_the_battlefield,
            "Whenever equipped creature deals combat damage to a player, exile up to one target creature you own, then search your library for a basic land card. Put both cards onto the battlefield under your control, then shuffle.",
        )
        .targets(&[targets::CREATURE_YOU_OWN.between(0, 1)]),
        equip(mana("{2}"), "Equip {2}"),
    ],
    statics: &[
        static_ability(Layer::Ability, attached_object, protection_from_green_and_white, "Equipped creature has protection from green and from white."),
        static_ability(Layer::PtModify, attached_object, statics::plus_pt::<2, 2>, "Equipped creature gets +2/+2.").continues(),
    ],
    ..oracle::SWORD_OF_HEARTH_AND_HOME
};
