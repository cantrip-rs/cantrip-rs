use cantrip_api::*;
use cantrip_mechanics::{targets, unearth};
use cantrip_oracle as oracle;

/// "Return target permanent you control to its owner's hand. If it has unearth, instead exile it, then return that card to its
/// owner's hand." (CR 400.3, 702.84a): whether it has unearth is asked of the permanent as the ability resolves, however it came to
/// the battlefield, so one that was cast is exiled first too. The card is then a new object in exile (CR 400.7), so unearth's
/// own replacement does not stop it going to the hand. A target that has become illegal is left alone (CR 608.2b).
fn return_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    if !unearth::has_unearth(g, permanent) {
        g.return_to_hand(&[permanent]);
        return Ok(());
    }
    let exiled = g.exile(permanent);
    if g.obj(exiled).zone.is(ZoneKind::Exile) {
        g.return_to_hand(&[exiled]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{W}"),
        return_it,
        "{2}{W}: Return target permanent you control to its owner's hand. If it has unearth, instead exile it, then return that card to its owner's hand. Activate only during your turn.",
    )
    .targets(&[targets::PERMANENT_YOU_CONTROL])
    .timing(Timing::OwnTurn)],
    ..oracle::METICULOUS_EXCAVATION
};
