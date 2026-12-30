use cantrip_api::*;
use cantrip_mechanics::{choose, cost_reduction, lands, library, triggers};
use cantrip_oracle as oracle;

/// The cards of every player are milled together (CR 701.17, 101.4); then the spells are cast as this resolves, at most one of the
/// cards of each player, in the order the caster chooses (CR 608.2g; its ruling). A milled card is its owner's, wherever a
/// replacement effect put it.
fn mill_then_cast_one_of_each_players(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let many = g.event_objects(item).len() as u32;
    let mut left = library::each_player_mills(g, many).cards;
    g.end_sentence();
    loop {
        choose::cast_up_to_free(g, item.controller, item.object, &left, 1)?;
        // The one just cast is on the stack; another may have gone elsewhere to pay for it.
        let on_the_stack = |&card: &ObjectId| g.obj(card).became.is_some_and(|now| g.obj(now).zone.is(ZoneKind::Stack));
        let Some(cast) = left.iter().copied().find(on_the_stack) else { return Ok(()) };
        let player = g.obj(cast).owner;
        left.retain(|&card| g.obj(card).owner != player);
    }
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
