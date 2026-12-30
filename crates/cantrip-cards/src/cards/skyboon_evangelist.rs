use cantrip_api::*;
use cantrip_mechanics::{effects, support, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature with a counter on it attacks one of your opponents" (CR 508.1, 508.3b): any player's creature, with a counter of
/// any kind as it is declared, that attacks a player who is an opponent of the ability's controller - not a planeswalker of theirs.
fn creature_with_a_counter_attacks_an_opponent(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::creature_attacks_one_of_your_opponents(q, me, event)?;
    let attacker = fired.subject.object()?;
    if q.obj(attacker).has_counters() { Fired::about(Target::Object(attacker)) } else { None }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        support::enters_support::<6>(
            "When this creature enters, support 6. (Put a +1/+1 counter on each of up to six other target creatures.)",
        ),
        triggered(
            when_asked(EventMask::ATTACKS, creature_with_a_counter_attacks_an_opponent),
            effects::subject_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Flying]).0 }>,
            "Whenever a creature with a counter on it attacks one of your opponents, that creature gains flying until end of turn.",
        ),
    ],
    ..oracle::SKYBOON_EVANGELIST
};
