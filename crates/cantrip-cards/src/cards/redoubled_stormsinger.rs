use cantrip_api::*;
use cantrip_mechanics::{combat::choose_attack_target, delayed, history::entered_this_turn, triggers::THIS_ATTACKS};
use cantrip_oracle as oracle;

/// "For each creature token you control that entered this turn, create a tapped and attacking token that's a copy of that token"
/// (CR 111.1, 508.4, 707.2): the tokens are read once, as the trigger resolves, so the copies are not copied. Each copy attacks
/// the player or planeswalker its controller chooses (CR 508.4), asked only where there is a choice, and they all enter together
/// (CR 603.6a). There is always something to attack: an opponent still in the
/// game is one (`enter_attacking_targets`), a player "can't be attacked" too (CR 508.4c).
fn copies_of_new_creature_tokens_attacking(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let tokens: Vec<ObjectId> = g
        .permanents_of(you)
        .into_iter()
        .filter(|&t| g.obj(t).token && g.chars(t).is(CardType::Creature) && entered_this_turn(g.history(), t))
        .collect();
    let others = g.enter_attacking_targets(you);
    let mut attacking: Vec<(Copiable, EntersAttacking)> = Vec::new();
    for token in tokens {
        if let Some(defender) = choose_attack_target(g, you, item.object)? {
            attacking.push((g.copiable_values(token), EntersAttacking { defender, others: others.clone() }));
        }
    }
    if attacking.is_empty() {
        return Ok(());
    }
    let copies = g.create_token_copies_attacking_each(&attacking, you, true)?;
    // "At the beginning of the next end step, sacrifice those tokens" (CR 603.7c): the delayed ability is card ability 0.
    delayed::at_next_end_step_about(g, item, 0, &copies);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        copies_of_new_creature_tokens_attacking,
        "Whenever this creature attacks, for each creature token you control that entered this turn, create a tapped and attacking token that's a copy of that token. At the beginning of the next end step, sacrifice those tokens.",
    )],
    delayed: &[delayed_trigger(delayed::sacrifice_created, "At the beginning of the next end step, sacrifice those tokens.")],
    ..oracle::REDOUBLED_STORMSINGER
};
