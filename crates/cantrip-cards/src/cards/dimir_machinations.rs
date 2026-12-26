use cantrip_api::*;
use cantrip_mechanics::{targets, top_of_library, transmute::transmute};
use cantrip_oracle as oracle;

/// "Look at the top three cards of target player's library. Exile any number of those cards, then put the rest back in any order"
/// (CR 701.20e, 401.4): the spell's controller looks, chooses and orders, whoever's library it is. A shorter library shows what it has
/// (CR 609.3).
fn exile_any_of_the_top_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(owner) = targets::player(g, item, 0) else { return Ok(()) };
    let looked = top_of_library(g, owner, 3);
    if looked.is_empty() {
        return Ok(());
    }
    g.look_at(item.controller, &looked);
    let ask = RequestKind::DistributeCards {
        source: item.object,
        cards: looked.clone(),
        destinations: [DestinationKind::LibraryTop, DestinationKind::Exile]
            .map(|kind| Destination { kind, min: 0, max: u32::MAX, eligible: looked.clone() })
            .to_vec(),
        may_shuffle: false,
    };
    let kept = match g.ask(item.controller, ask)? {
        Answer::Placements { placements, .. } => placements[0].clone(),
        _ => Vec::new(),
    };
    let exiled: Vec<ObjectId> = looked.into_iter().filter(|card| !kept.contains(card)).collect();
    g.exile_all(&exiled);
    g.arrange_library(owner, &kept, &[]);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], exile_any_of_the_top_three),
    abilities: &[transmute(
        mana("{1}{B}{B}"),
        "Transmute {1}{B}{B} ({1}{B}{B}, Discard this card: Search your library for a card with the same mana value as this card, reveal it, put it into your hand, then shuffle. Transmute only as a sorcery.)",
    )],
    ..oracle::DIMIR_MACHINATIONS
};
