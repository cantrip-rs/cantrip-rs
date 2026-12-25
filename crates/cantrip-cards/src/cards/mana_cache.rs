use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "At the beginning of each player's end step, put a charge counter on this enchantment for each untapped land that player
/// controls." (CR 603.2). The trigger's subject is the player whose end step it is.
fn charge_for_each_untapped_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(player) = item.subject else { return Ok(()) };
    let untapped = g.permanents_of(player).into_iter().filter(|&id| g.chars(id).is(CardType::Land) && !g.state().obj(id).tapped).count();
    g.add_counters(item.object, CounterKind::Charge, untapped as i32);
    Ok(())
}

/// "Any player may activate this ability but only during their turn before the end step." The activator must be the active
/// player, and the step must come before the end step (CR 602.2, 602.5b).
fn any_player_during_their_turn_before_end_step(q: &dyn Query, _: &Asker, player: PlayerId) -> bool {
    let turn = &q.state().turn;
    player == turn.active && turn.step() < Step::End
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::EACH_PLAYERS_END_STEP, charge_for_each_untapped_land, "At the beginning of each player's end step, put a charge counter on this enchantment for each untapped land that player controls."),
        mana_ability(remove_counters(CounterKind::Charge, 1), add(Mana::C), "Remove a charge counter from this enchantment: Add {C}. Any player may activate this ability but only during their turn before the end step.")
            .activated_by(any_player_during_their_turn_before_end_step),
    ],
    ..oracle::MANA_CACHE
};
