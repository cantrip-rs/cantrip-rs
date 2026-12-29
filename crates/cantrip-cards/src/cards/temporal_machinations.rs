use cantrip_api::*;
use cantrip_mechanics::{artifacts_you_control, effects, targets};
use cantrip_oracle as oracle;

/// "Return target creature to its owner's hand. If you control an artifact, draw a card." The check is made after the creature leaves,
/// so a returned artifact creature that was yours no longer counts (CR 608.2c).
fn return_target_creature_then_draw_if_you_control_an_artifact(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_first_target_to_hand(g, item)?;
    g.end_sentence();
    if artifacts_you_control(&*g, item.controller) > 0 {
        effects::draw(g, item, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], return_target_creature_then_draw_if_you_control_an_artifact),
    ..oracle::TEMPORAL_MACHINATIONS
};
