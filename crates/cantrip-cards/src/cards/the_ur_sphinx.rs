use cantrip_api::*;
use cantrip_mechanics::{choose, cost_reduction, lands, library, triggers};
use cantrip_oracle as oracle;

/// The cards of every player are milled together (CR 701.17, 101.4); then the spells are cast one after another as this resolves,
/// at most one of the cards of each player (CR 608.2g; its ruling). A milled card is its owner's, wherever a replacement effect put it.
fn mill_then_cast_one_of_each_players(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let many = g.event_objects(item).len() as u32;
    let milled = library::each_player_mills(g, many).cards;
    g.end_sentence();
    let players: Vec<PlayerId> = g.state().apnap().collect();
    for player in players {
        let theirs: Vec<ObjectId> = milled.iter().copied().filter(|&card| g.obj(card).owner == player).collect();
        choose::cast_up_to_free(g, item.controller, item.object, &theirs, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    cost_changes: &[cost_reduction::subtype_spells_you_cast::<1, { lands::sub(Subtype::Sphinx) }>],
    cost_changes_function_in: ZoneKinds::of(&[ZoneKind::Command, ZoneKind::Battlefield]),
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, triggers::you_attack_with_a_creature_of_subtype::<{ lands::sub(Subtype::Sphinx) }>),
        mill_then_cast_one_of_each_players,
        "Whenever one or more Sphinxes you control attack, each player mills that many cards. For each player, you may cast a card that player milled this way without paying its mana cost.",
    )
    .once_per_batch()],
    ..oracle::THE_UR_SPHINX
};
