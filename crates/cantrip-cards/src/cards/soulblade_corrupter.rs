use cantrip_api::*;
use cantrip_mechanics::{effects, partner_with};
use cantrip_oracle as oracle;

/// "Whenever a creature with a +1/+1 counter on it attacks one of your opponents" (CR 508.1, 603.2): an attack declared
/// against a player who is an opponent of the controller (CR 506.2), by a creature that has a +1/+1 counter on it as the
/// attack is declared. An attack on a planeswalker or a battle is not an attack on a player. Any creature qualifies, not only
/// one the controller controls.
fn creature_with_a_plus_one_counter_attacks_an_opponent(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, defender: Target::Player(p), .. }
            if *p != me.controller && q.obj(*attacker).counters(CounterKind::PlusOne) > 0 =>
        {
            Fired::about(Target::Object(*attacker))
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        partner_with!(
            "Soulblade Renewer",
            "Partner with Soulblade Renewer (When this creature enters, target player may put Soulblade Renewer into their hand from their library, then shuffle.)"
        ),
        triggered(
            when_asked(EventMask::ATTACKS, creature_with_a_plus_one_counter_attacks_an_opponent),
            effects::subject_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Deathtouch]).0 }>,
            "Whenever a creature with a +1/+1 counter on it attacks one of your opponents, that creature gains deathtouch until end of turn.",
        ),
    ],
    ..oracle::SOULBLADE_CORRUPTER
};
