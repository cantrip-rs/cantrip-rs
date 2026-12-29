use cantrip_api::*;
use cantrip_mechanics::{library, targets};
use cantrip_oracle as oracle;

/// "Put target creature on the bottom of its owner's library. That creature's controller reveals cards from the top of their library
/// until they reveal a creature card. The player puts that card onto the battlefield and the rest on the bottom of their library in any
/// order." (CR 400.3, 608.2h, 701.20a, 401.4). The controller is read before it leaves.
fn swap_for_the_next_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let player = g.controller(creature);
    g.put_into_library(&[creature], LibraryPlace::Bottom);
    g.end_sentence();
    let (found, rest) = library::reveal_until_n(g, player, 1, &|q, c| q.chars(c).is(CardType::Creature));
    let found: Vec<(ObjectId, PlayerId)> = found.into_iter().map(|card| (card, player)).collect();
    g.put_all_onto_battlefield(&found)?;
    let bottom = library::ask_library_order(g, player, item.object, &rest, DestinationKind::LibraryBottom)?;
    g.arrange_library(player, &[], &bottom);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{U}").and(TAP),
        swap_for_the_next_creature,
        "{2}{U}, {T}: Put target creature on the bottom of its owner's library. That creature's controller reveals cards from the top of their library until they reveal a creature card. The player puts that card onto the battlefield and the rest on the bottom of their library in any order. Activate only as a sorcery.",
    )
    .targets(&[targets::CREATURE])
    .sorcery_speed()],
    ..oracle::PROTEUS_STAFF
};
