use cantrip_api::*;
use cantrip_mechanics::{attach, triggers};
use cantrip_oracle as oracle;

/// "Destroy all Auras attached to that creature" (CR 509.3a, 509.3d, 701.8a): the creature the trigger is about, the other one in the
/// block, so the Mystic's own Auras are not touched.
fn destroy_auras_on_that_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let hosts: Vec<ObjectId> = item.subject.object().into_iter().collect();
    attach::destroy_all_auras_attached_to(g, item, &hosts);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::BLOCKS, triggers::blocks_or_becomes_blocked),
        destroy_auras_on_that_creature,
        "Whenever this creature blocks or becomes blocked by a creature, destroy all Auras attached to that creature.",
    )],
    ..oracle::TREEFOLK_MYSTIC
};
