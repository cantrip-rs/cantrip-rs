use cantrip_api::*;
use cantrip_mechanics::{fight, prevention, targets};
use cantrip_oracle as oracle;

/// "That player" (CR 608.2c): the opponent during whose turn the spell is cast, that is, the player whose turn it is. A copy made by
/// someone else is about the same player, so this asks the turn and not the controller.
fn creature_of_the_player_whose_turn_it_is(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_filter(q, asker, t) && matches!(t, Target::Object(id) if q.controller(id) == q.state().turn.active)
}

/// "Cast this spell only during an opponent's turn." (CR 601.3), however it is cast, for free included.
fn during_an_opponents_turn(q: &dyn Query, asker: &Asker) -> bool {
    q.state().opponents(asker.controller).any(|p| p == q.state().turn.active)
}

/// "Tap target creature that player controls. That creature deals damage equal to its power to the player. Prevent all combat damage
/// that would be dealt to and dealt by the creature this turn." (CR 701.26a, 120.3, 608.2b-c, 615.1): the tap is part of the effect,
/// so a tapped creature is a legal target (the ruling); the power is read after the tap, as the creature is then; the creature is
/// the damage's source. The prevention is of combat damage alone, so it does not stop the damage just dealt.
fn tap_it_it_deals_its_power_to_that_player(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let player = g.state().turn.active;
    g.tap(creature);
    g.end_sentence();
    let amount = fight::damage_equal_to_power(g, creature);
    g.damage(creature, Target::Player(player), amount);
    g.end_sentence();
    g.add_effect(
        item.object,
        creature,
        EffectKind::Prevention { card: item.ability.card, index: 0, to: Target::None, shield: Shield::All },
        Duration::EndOfTurn,
    );
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(creature_of_the_player_whose_turn_it_is)], tap_it_it_deals_its_power_to_that_player),
    cast_only_if: Some(during_an_opponents_turn),
    granted_preventions: &[prevention::COMBAT_DAMAGE_DEALT_TO_AND_BY.text("Prevent all combat damage that would be dealt to and dealt by the creature this turn.")],
    ..oracle::DELIRIUM
};
