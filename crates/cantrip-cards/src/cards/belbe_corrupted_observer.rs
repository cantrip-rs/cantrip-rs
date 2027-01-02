use cantrip_api::*;
use cantrip_mechanics::{history, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of each postcombat main phase" (CR 505.1a, 603.2): any player's, one an effect added included; the
/// subject is the active player.
fn each_postcombat_main_phase(q: &dyn Query, _: ObjectId, event: &Event) -> Option<Fired> {
    triggers::each_players_step(q, event, Step::PostcombatMain)
}

/// "The active player adds {C}{C} for each of your opponents who lost life this turn" (CR 106.4, 119.3, 608.2h): counted as
/// the ability resolves, an opponent who has since left the game included (CR 800.4i; the ruling).
fn active_player_adds_mana(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(active) = item.subject else { return Ok(()) };
    let lost = history::opponents_who_lost_life_this_turn(g, item.controller) as u32;
    if lost > 0 {
        g.add_mana(active, Mana::C, 2 * lost);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::STEP_BEGAN, each_postcombat_main_phase),
        active_player_adds_mana,
        "At the beginning of each postcombat main phase, the active player adds {C}{C} for each of your opponents who lost life this turn.",
    )
    .produces_mana()],
    ..oracle::BELBE_CORRUPTED_OBSERVER
};
