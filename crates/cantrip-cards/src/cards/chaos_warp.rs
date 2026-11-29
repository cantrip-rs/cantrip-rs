use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "The owner of target permanent shuffles it into their library, then reveals the top card of their library. If it's a
/// permanent card, they put it onto the battlefield."
///
/// The permanent goes to its owner's library whoever controls it (CR 108.3, 400.3); a token's owner is the player it was
/// created under (CR 111.2), and it ceases to exist there, but that library is shuffled all the same (CR 701.24c, the
/// ruling), as it is when a replacement sends the permanent elsewhere (a commander to the command zone, CR 903.9b). Then
/// the owner reveals the top card (CR 701.20a): a token shuffled in is still in the library until the state-based actions
/// (CR 111.7), but it is no card (CR 108.2b), so the top card is the highest card under it, and a library with no card in
/// it reveals nothing. The owner puts the card onto the battlefield under their own control if it is a permanent card
/// (CR 110.4a, 110.2a); one that can't enter (an Aura with nothing to enchant, CR 303.4g) stays on top, as does a card
/// that is not a permanent card. An illegal target makes the spell do nothing (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    let owner = g.obj(permanent).owner;
    g.put_into_library(&[permanent], LibraryPlace::ShuffledIn);
    let Some(top) = g.state().library_top(owner) else { return Ok(()) };
    g.reveal(owner, &[top]);
    if targets::is_permanent_card(&g.chars(top)) {
        g.put_onto_battlefield_by(top, owner, false, owner)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PERMANENT], effect),
    ..oracle::CHAOS_WARP
};
