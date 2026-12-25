use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// Asks `owner` which of the attacking creatures they own go to the top of their library and which to the bottom, each pile in the
/// order they want (CR 401.4): one question, the top pile and then the bottom pile. Nothing is asked of an owner of none.
fn ask_piles(g: &mut dyn Game, owner: PlayerId, source: ObjectId, creatures: Vec<ObjectId>) -> Result<(Vec<ObjectId>, Vec<ObjectId>), Suspend> {
    if creatures.is_empty() {
        return Ok((Vec::new(), Vec::new()));
    }
    let pile = |kind| Destination { kind, min: 0, max: u32::MAX, eligible: creatures.clone() };
    let destinations = vec![pile(DestinationKind::LibraryTop), pile(DestinationKind::LibraryBottom)];
    match g.ask(owner, RequestKind::DistributeCards { source, cards: creatures.clone(), destinations, may_shuffle: false })? {
        Answer::Placements { placements, .. } => Ok((placements[0].clone(), placements[1].clone())),
        _ => Ok((Vec::new(), creatures)),
    }
}

/// "For each attacking creature, its owner puts it on their choice of the top or bottom of their library": the creatures attacking
/// as the spell resolves, whoever controls them. Each owner (CR 108.3) makes all of their choices, the active player first and
/// then the others in turn order, and then every creature moves at once (CR 101.4).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let attackers: Vec<ObjectId> = effects::creatures_on_the_battlefield(g).into_iter().filter(|&id| g.is_attacking(id)).collect();
    let owners: Vec<PlayerId> = g.state().apnap().collect();
    let mut moving = Vec::new();
    let mut tops = Vec::new();
    for owner in owners {
        let theirs = attackers.iter().copied().filter(|&id| g.obj(id).owner == owner).collect();
        let (top, bottom) = ask_piles(g, owner, item.object, theirs)?;
        moving.extend(top.iter().chain(&bottom).copied());
        tops.push((owner, top));
    }
    g.put_into_library(&moving, LibraryPlace::Bottom);
    // All of them moved together to the bottom, in the order chosen; those chosen for the top are now lifted there. What a merged
    // permanent became is each of its cards (CR 731.3c).
    for (owner, top) in tops {
        let became: Vec<ObjectId> = top.iter().flat_map(|&id| g.became_all(id)).collect();
        let lifted: Vec<ObjectId> = g.state().library_cards(owner).filter(|card| became.contains(card)).collect();
        g.arrange_library(owner, &lifted, &[]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    ..oracle::AETHERSPOUTS
};
