use cantrip_api::*;
use cantrip_oracle as oracle;

/// The creature itself, for "can only attack alone".
fn this_creature(_: &dyn Query, asker: &Asker, attacker: ObjectId) -> bool {
    attacker == asker.source
}

/// "Whenever this creature attacks a player and isn't blocked" (CR 509.1h): the player it is attacking as blocks are made, the
/// subject; attacking a planeswalker or a battle is not attacking a player (the ruling).
fn this_attacks_a_player_and_isnt_blocked(_: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Unblocked { attacker, defender: Target::Player(p), .. } if *attacker == asker.source => Fired::about(Target::Player(*p)),
        _ => None,
    }
}

/// "That player's life total becomes 1. This creature assigns no combat damage this combat." (CR 119.5, 510.1a.)
fn life_total_becomes_1(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Player(p) = item.subject {
        g.set_life_total(p, 1);
    }
    g.add_effect(item.object, item.object, EffectKind::NoCombatDamageAssignment, Duration::EndOfCombat);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // "Can only attack alone" (CR 506.5, 508.1c): a declaration with this creature has no other attacker.
    combat_groups: &[CombatGroupRule { role: CombatRole::Attacker, about: Some(this_creature), at_least: 0, at_most: 1 }],
    abilities: &[triggered(
        when_asked(EventMask::UNBLOCKED, this_attacks_a_player_and_isnt_blocked),
        life_total_becomes_1,
        "Whenever this creature attacks a player and isn't blocked, that player's life total becomes 1. This creature assigns no combat damage this combat.",
    )],
    ..oracle::MASTER_OF_CRUELTIES
};
