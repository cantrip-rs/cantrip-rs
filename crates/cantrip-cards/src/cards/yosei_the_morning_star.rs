use cantrip_api::*;
use cantrip_mechanics::{targets, triggers::THIS_DIES};
use cantrip_oracle as oracle;

fn permanent_that_player_controls(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::controlled_by_the_first_target_player(q, id))
}

/// "Target player skips their next untap step. Tap up to five target permanents that player controls." Each sentence is done for the
/// targets still legal (CR 608.2b): with the player illegal, the permanents are tapped and nothing is skipped; with every permanent
/// illegal, or none chosen, the player still skips. The permanents are tapped together (CR 701.26a).
fn skip_untap_and_tap_five(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = targets::player(g, item, 0) {
        g.skip_next(item, player, SkippedPart::UntapStep);
    }
    g.end_sentence();
    let permanents: Vec<ObjectId> = g.state().spec_targets(item, 1).filter_map(|slot| targets::object(g, item, slot)).collect();
    g.tap_together(&permanents);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_DIES,
        skip_untap_and_tap_five,
        "When Yosei dies, target player skips their next untap step. Tap up to five target permanents that player controls.",
    )
    .targets(&[targets::PLAYER, target(permanent_that_player_controls).between(0, 5)])],
    ..oracle::YOSEI_THE_MORNING_STAR
};
