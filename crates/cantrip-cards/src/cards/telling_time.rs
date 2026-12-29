use cantrip_api::*;
use cantrip_mechanics::top_of_library;
use cantrip_oracle as oracle;

/// "Look at the top three cards of your library. Put one of those cards into your hand, one on top of your library, and one on
/// the bottom of your library." (CR 701.20e, 401.4): the three are placed at once by one answer. A library of fewer cards fills
/// the hand, then the top, then the bottom, in the order given (the ruling, CR 609.3).
fn look_and_place(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let looked = top_of_library(g, you, 3);
    if looked.is_empty() {
        return Ok(());
    }
    g.look_at(you, &looked);
    let n = looked.len() as u32;
    let pile = |kind, position: u32| {
        let count = u32::from(n > position);
        Destination { kind, min: count, max: count, eligible: looked.clone() }
    };
    let ask = RequestKind::DistributeCards {
        source: item.object,
        cards: looked.clone(),
        destinations: vec![pile(DestinationKind::Hand, 0), pile(DestinationKind::LibraryTop, 1), pile(DestinationKind::LibraryBottom, 2)],
        may_shuffle: false,
    };
    let Answer::Placements { placements, .. } = g.ask(you, ask)? else { return Ok(()) };
    let [hand, top, bottom] = [0, 1, 2].map(|i| placements.get(i).cloned().unwrap_or_default());
    g.return_to_hand(&hand);
    g.arrange_library(you, &top, &bottom);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], look_and_place), ..oracle::TELLING_TIME };
