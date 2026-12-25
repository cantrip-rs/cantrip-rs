use cantrip_api::*;
use cantrip_mechanics::{prevention, triggers};
use cantrip_oracle as oracle;

/// "If that player has another opponent who isn't being attacked" (CR 603.4): "that player" is the attacking player, "another" one
/// that isn't you. An attack on a player's planeswalker or battle is no attack on the player (CR 508.1b).
fn another_opponent_is_not_attacked(q: &dyn Query, me: &Asker) -> bool {
    let state = q.state();
    state.opponents(state.turn.active).any(|p| p != me.controller && !state.attackers.iter().any(|a| a.target == Target::Player(p)))
}

/// Until the combat ends (CR 511.2, 611.2a): a later combat of the turn is not covered.
fn prevent_combat_damage_to_you_this_combat(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let shield = EffectKind::Prevention { card: item.ability.card, index: 0, to: Target::Player(item.controller), shield: Shield::All };
    g.add_effect(item.object, item.object, shield, Duration::EndOfCombat);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::AN_OPPONENT_ATTACKS_YOU,
        prevent_combat_damage_to_you_this_combat,
        "Whenever a player attacks you, if that player has another opponent who isn't being attacked, prevent all combat damage that would be dealt to you this combat.",
    )
    .condition(another_opponent_is_not_attacked)],
    granted_preventions: &[prevention::COMBAT_DAMAGE.text("prevent all combat damage that would be dealt to you this combat.")],
    ..oracle::SUPPRESSOR_SKYGUARD
};
