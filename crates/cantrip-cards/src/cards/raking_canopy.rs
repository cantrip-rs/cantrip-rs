use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature with flying attacks you" (CR 508.1m, 603.2): the player, not a planeswalker they control. Flying is checked
/// only as the creature is declared as an attacker.
fn creature_with_flying_attacks_you(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, .. } if targets::has_flying_creature(q, *attacker) => triggers::creature_attacks_you(q, me, event),
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, creature_with_flying_attacks_you),
        effects::damage_that_creature::<4>,
        "Whenever a creature with flying attacks you, this enchantment deals 4 damage to it.",
    )],
    ..oracle::RAKING_CANOPY
};
