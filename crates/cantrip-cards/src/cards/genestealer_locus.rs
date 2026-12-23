use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "Whenever a creature attacks one of your opponents" (CR 508.3a): any creature, whoever controls it, declared attacking a player
/// other than this ability's controller; one attacking a planeswalker or a battle attacks no player.
fn creature_attacks_an_opponent(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, defender: Target::Player(p), .. } if *p != me.controller => Fired::about(Target::Object(*attacker)),
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::CREATURE_ATTACKS_YOU,
            triggers::subject_gets::<-1, 0>,
            "Neurotraumal Rod — Whenever a creature attacks you, it gets -1/-0 until end of turn.",
        ),
        triggered(
            when_asked(EventMask::ATTACKS, creature_attacks_an_opponent),
            triggers::subject_gets::<0, 1>,
            "Whenever a creature attacks one of your opponents, it gets +0/+1 until end of turn.",
        ),
    ],
    ..oracle::GENESTEALER_LOCUS
};
