use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Tap target permanent. If it's an artifact, destroy it. Draw a card." (CR 701.26a, 701.8a, 121.1): the target is tapped, then it is
/// destroyed if it is an artifact, read as it is then; the card is drawn last.
fn tap_target_permanent_destroy_it_if_artifact_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    g.tap(permanent);
    g.end_sentence();
    if g.chars(permanent).is(CardType::Artifact) {
        g.destroy(permanent);
    }
    g.end_sentence();
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PERMANENT], tap_target_permanent_destroy_it_if_artifact_then_draw),
    ..oracle::TOPPLE_THE_STATUE
};
