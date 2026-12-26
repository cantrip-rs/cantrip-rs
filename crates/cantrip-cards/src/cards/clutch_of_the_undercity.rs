use cantrip_api::*;
use cantrip_mechanics::{targets, transmute::transmute};
use cantrip_oracle as oracle;

/// "Return target permanent to its owner's hand. Its controller loses 3 life." The controller is the one it had as it was
/// returned (CR 608.2h); a target that is no longer a legal one does nothing (CR 608.2b). Transmute {1}{U}{B} (CR 702.53a).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    let controller = g.controller(permanent);
    g.return_to_hand(&[permanent]);
    g.lose_life(controller, 3);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PERMANENT], effect),
    abilities: &[transmute(
        mana("{1}{U}{B}"),
        "Transmute {1}{U}{B} ({1}{U}{B}, Discard this card: Search your library for a card with the same mana value as this card, reveal it, put it into your hand, then shuffle. Transmute only as a sorcery.)",
    )],
    ..oracle::CLUTCH_OF_THE_UNDERCITY
};
