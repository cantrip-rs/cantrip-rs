use cantrip_api::*;
use cantrip_mechanics::{damage_target, effects, history, targets};
use cantrip_oracle as oracle;

/// "Play with Fire deals 2 damage to any target. If a player is dealt damage this way, scry 1." A player the damage actually reached (CR
/// 120.3) is read from the damage events this resolution recorded: damage that was prevented names none (CR 615.6), and damage redirected
/// to a player names that player though the target was a creature (CR 614.9). With its one target illegal the spell does not resolve
/// (CR 608.2b).
fn damage_then_scry_if_a_player(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let before = g.history().head() as usize;
    damage_target(g, item, 0, 2);
    g.end_sentence();
    if history::players_dealt_damage_by(g.history(), item.object, before).is_empty() { Ok(()) } else { effects::scry_one(g, item) }
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::ANY], damage_then_scry_if_a_player), ..oracle::PLAY_WITH_FIRE };
