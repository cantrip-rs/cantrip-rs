use cantrip_api::*;
use cantrip_mechanics::crew::crew;
use cantrip_mechanics::{artifacts_you_control, effects, triggers};
use cantrip_oracle as oracle;

static ASK: Question = Question::new(
    "JackdawDiscardsHand",
    "discard your hand to draw a card for each artifact you control?",
    "",
    "Discard your hand",
    "Don't",
);

/// "Whenever Jackdaw deals combat damage to a player, you may discard your hand. If you do, draw a card for each artifact you
/// control" (CR 510.2, 603.2, 701.9, 121.1): asked as the trigger resolves. Choosing to discard an empty hand still counts as
/// discarding it (nothing leaves), so the draw follows the yes; the artifacts are counted after the discard, which moves none.
fn may_discard_hand_then_draw_per_artifact(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::may_discard_hand(g, item, &ASK)?.is_none() {
        return Ok(());
    }
    let artifacts = artifacts_you_control(g, item.controller) as u32;
    g.draw(item.controller, artifacts);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
            may_discard_hand_then_draw_per_artifact,
            "Whenever Jackdaw deals combat damage to a player, you may discard your hand. If you do, draw a card for each artifact you control.",
        ),
        crew(3, "Crew 3"),
    ],
    ..oracle::JACKDAW
};
