use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever Shredder attacks a player, for each other opponent, create a token that's a copy of Shredder tapped and attacking that
/// player, except it isn't legendary. Sacrifice those tokens at end of combat" (CR 508.4, 707.2, 603.7c): each token attacks the
/// other opponent it is made for, not the player Shredder attacks; they enter together and were never declared as attackers (CR
/// 508.4). The trigger is about a player attacked (CR 508.1m), so attacking a planeswalker makes nothing, and in a game of two
/// players there is no other opponent.
fn copy_for_each_other_opponent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(attacked) = item.subject else { return Ok(()) };
    let you = item.controller;
    let others: Vec<PlayerId> = g.state().opponents(you).filter(|&p| p != attacked).collect();
    if others.is_empty() {
        return Ok(());
    }
    let values = g.copiable_values(item.object).nonlegendary();
    let copies: Vec<(Copiable, EntersAttacking)> = others.iter().map(|&p| (values, EntersAttacking::exactly(Target::Player(p)))).collect();
    let tokens = g.create_token_copies_attacking_each(&copies, you, true)?;
    delayed::at_end_of_combat_about(g, item, 0, &tokens);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when(EventMask::ATTACKS, triggers::this_attacks_defender),
            copy_for_each_other_opponent,
            "Whenever Shredder attacks a player, for each other opponent, create a token that's a copy of Shredder tapped and attacking that player, except it isn't legendary. Sacrifice those tokens at end of combat.",
        ),
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_SUBJECT,
            effects::subject_player_loses_half_their_life,
            "Whenever Shredder deals combat damage to a player, that player loses half their life, rounded up.",
        ),
    ],
    delayed: &[delayed_trigger(delayed::sacrifice_created, "Sacrifice those tokens at end of combat.")],
    ..oracle::SHREDDER_SHADOW_MASTER
};
