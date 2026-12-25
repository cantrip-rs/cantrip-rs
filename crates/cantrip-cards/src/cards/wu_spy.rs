use cantrip_api::*;
use cantrip_mechanics::{targets, top_of_library, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, look at the top two cards of target player's library. Put one of them into their graveyard."
/// (CR 701.20e, 115.1, 400.3, 608.2c): the controller of the creature looks at the top two cards of the targeted player's library
/// and chooses exactly one of them to put into that player's graveyard; the other stays on top of the library, where it was (CR 401.4).
/// A library of one card gives that card (CR 609.3); an empty one shows nothing.
fn look_at_top_two_put_one_into_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let looked = top_of_library(g, player, 2);
    if looked.is_empty() {
        return Ok(());
    }
    g.look_at(item.controller, &looked);
    // Destination 0 is the library top (the rest stays), destination 1 the graveyard (exactly one card).
    let ask = RequestKind::DistributeCards {
        source: item.object,
        cards: looked.clone(),
        destinations: vec![
            Destination { kind: DestinationKind::LibraryTop, min: 0, max: u32::MAX, eligible: looked.clone() },
            Destination { kind: DestinationKind::Graveyard, min: 1, max: 1, eligible: looked.clone() },
        ],
        may_shuffle: false,
    };
    let mut graveyard = Vec::new();
    if let Answer::Placements { placements, .. } = g.ask(item.controller, ask)? {
        graveyard = placements.get(1).cloned().unwrap_or_default();
    }
    g.put_into_graveyard(&graveyard);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        look_at_top_two_put_one_into_graveyard,
        "When this creature enters, look at the top two cards of target player's library. Put one of them into their graveyard.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::WU_SPY
};
