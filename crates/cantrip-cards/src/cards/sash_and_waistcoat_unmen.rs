use cantrip_api::*;
use cantrip_mechanics::{manifest, triggers};
use cantrip_oracle as oracle;

/// "Whenever a face-down creature attacks one of your opponents" (CR 508.1m, 708.2): whoever controls it, attacking the player, not
/// a planeswalker or battle of theirs; the trigger is about the creature.
fn face_down_creature_attacks_one_of_your_opponents(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, .. } if q.obj(*attacker).face_down => triggers::creature_attacks_one_of_your_opponents(q, me, event),
        _ => None,
    }
}

/// "It can't be blocked this combat" (CR 509.1b, 611.2a): turned face up since or not.
fn it_cant_be_blocked_this_combat(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(creature) = item.subject
        && g.is_on_battlefield(creature)
    {
        g.add_effect(item.object, creature, EffectKind::CantBeBlocked, Duration::EndOfCombat);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ATTACKS, face_down_creature_attacks_one_of_your_opponents),
            it_cant_be_blocked_this_combat,
            "Whenever a face-down creature attacks one of your opponents, it can't be blocked this combat.",
        ),
        ability(
            cost("{3}"),
            manifest::controller_manifests,
            "{3}: Manifest the top card of your library. Any player may activate this ability but only as a sorcery.",
        )
        .sorcery_speed()
        .any_player_may_activate(),
    ],
    ..oracle::SASH_AND_WAISTCOAT_UNMEN
};
