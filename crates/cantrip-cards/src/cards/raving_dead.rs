use cantrip_api::*;
use cantrip_mechanics::{library, triggers};
use cantrip_oracle as oracle;

/// "Choose an opponent at random. This creature attacks that player this combat if able." Among the opponents of the controller,
/// one is picked at random as the ability resolves, and the creature must attack that player this combat (CR 508.1d); with no
/// opponent there is nothing to choose.
fn choose_an_opponent_at_random_it_must_attack(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    if let Some(chosen) = library::random_of(g, &opponents) {
        g.add_effect(item.object, item.object, EffectKind::MustAttackAt(Target::Player(chosen)), Duration::EndOfCombat);
    }
    Ok(())
}

/// "That player loses half their life, rounded down" (CR 107.1a, 119.3): half of the life total it has as this is done,
/// rounded down, so a player at one life loses nothing. A life total of zero or less has no half to lose.
fn that_player_loses_half_their_life_rounded_down(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Player(player) = item.subject {
        let life = g.state().player(player).life;
        g.lose_life(player, life.max(0) / 2);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::BEGINNING_OF_YOUR_COMBAT,
            choose_an_opponent_at_random_it_must_attack,
            "At the beginning of combat on your turn, choose an opponent at random. This creature attacks that player this combat if able.",
        ),
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            that_player_loses_half_their_life_rounded_down,
            "Whenever this creature deals combat damage to a player, that player loses half their life, rounded down.",
        ),
    ],
    ..oracle::RAVING_DEAD
};
