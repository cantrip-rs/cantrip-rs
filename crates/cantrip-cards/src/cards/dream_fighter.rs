use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "This creature and that creature phase out" (CR 702.26b): both at once as the ability resolves, the other creature in the block
/// being the subject. If one of them has left the battlefield the other still phases out (CR 608.2). Each phases in during its
/// controller's next untap step (CR 702.26a).
fn phase_out_this_and_that_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(other) = item.subject.object() {
        g.phase_out(&[item.object, other]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::BLOCKS, triggers::blocks_or_becomes_blocked),
        phase_out_this_and_that_creature,
        "Whenever this creature blocks or becomes blocked by a creature, this creature and that creature phase out. (While they're phased out, they're treated as though they don't exist. Each one phases in before its controller untaps during their next untap step.)",
    )],
    ..oracle::DREAM_FIGHTER
};
