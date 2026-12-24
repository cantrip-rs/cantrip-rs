use cantrip_api::*;
use cantrip_mechanics::triggers::BEGINNING_OF_YOUR_COMBAT;
use cantrip_mechanics::{earthbend, statics, targets};
use cantrip_oracle as oracle;

/// "At the beginning of combat on your turn, earthbend 8, then untap that land" (CR 701.66a, 701.26b): the land chosen as the target
/// is earthbent with eight +1/+1 counters, and then, if it is still a legal target, untapped. An earthbend whose land is no longer
/// legal does nothing (CR 608.2b), so there is no land to untap either.
fn earthbend_8_then_untap_that_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(land) = targets::object(g, item, 0) else { return Ok(()) };
    earthbend::earthbend(g, item, 8)?;
    g.untap(land);
    Ok(())
}

/// "During your turn, Avatar Kyoshi has hexproof" (CR 702.11a): a static ability that only applies while it is its controller's turn.
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, statics::itself_during_your_turn, statics::have_hexproof, "During your turn, Avatar Kyoshi has hexproof.")],
    abilities: &[triggered(BEGINNING_OF_YOUR_COMBAT, earthbend_8_then_untap_that_land, "At the beginning of combat on your turn, earthbend 8, then untap that land.")
        .targets(&[earthbend::TARGET])],
    // The earthbend creates the delayed ability 0 (`earthbend::RETURN`) of this card.
    delayed: &[earthbend::RETURN],
    ..oracle::AVATAR_KYOSHI_EARTHBENDER
};
