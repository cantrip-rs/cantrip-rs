use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Whenever enchanted creature deals damage to a player" (CR 603.2, 120.2, 303.4): damage, combat or not, dealt by the
/// creature this Aura is attached to, to any player - an opponent of the Aura's controller or not, the creature's own
/// controller included. Each damage event is one player and one trigger (CR 603.2c); zero damage is no event (CR 120.8,
/// the core). The player dealt damage is the subject, "that player".
fn enchanted_creature_deals_damage_to_a_player(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source, target: Target::Player(player), .. } if q.attached_to(asker.source) == Some(*source) => {
            Fired::about(Target::Player(*player))
        }
        _ => None,
    }
}

/// "Target creature that player controls" (CR 115.1, 603.3d): a creature controlled by the player the damage was dealt to,
/// the trigger's subject. With none, the trigger is removed from the stack.
fn creature_that_player_controls(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::controlled_by_that_player(q, id) && q.chars(id).is(CardType::Creature))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, enchanted_creature_deals_damage_to_a_player),
        effects::return_first_target_to_hand,
        "Whenever enchanted creature deals damage to a player, return target creature that player controls to its owner's hand.",
    )
    .targets(&[target(creature_that_player_controls)])],
    enchant: Some(targets::CREATURE),
    ..oracle::SIGIL_OF_SLEEP
};
