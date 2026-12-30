use cantrip_api::*;
use cantrip_mechanics::{delayed, triggers};
use cantrip_oracle as oracle;

const TEXT: &str = "Whenever this creature blocks a creature, return that creature to its owner's hand at end of combat.";

fn return_that_creature_at_end_of_combat(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    delayed::at_end_of_combat(g, item, 0, item.subject);
    Ok(())
}

/// Defender is a core keyword. A creature that left the battlefield before the end of combat is a new object and stays
/// where it is (CR 603.7c, 400.7); the Wall need not still be there (CR 603.7).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(when_asked(EventMask::BLOCKS, triggers::this_blocks_a_creature), return_that_creature_at_end_of_combat, TEXT)],
    delayed: &[delayed_trigger(delayed::return_subject_to_hand, TEXT)],
    ..oracle::WALL_OF_TEARS
};
