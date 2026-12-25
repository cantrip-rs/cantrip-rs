use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Tap that creature. That creature doesn't untap during its controller's next untap step." (CR 701.26a, 502.3, 608.2c): two
/// sentences about the creature blocked, the second true of one already tapped too.
fn tap_and_freeze(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = item.subject.object() else { return Ok(()) };
    g.tap(creature);
    g.end_sentence();
    effects::that_creature_doesnt_untap(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::BLOCKS, triggers::this_blocks_a_creature),
        tap_and_freeze,
        "Whenever this creature blocks a creature, tap that creature. That creature doesn't untap during its controller's next untap step.",
    )],
    ..oracle::VERTIGO_SPAWN
};
