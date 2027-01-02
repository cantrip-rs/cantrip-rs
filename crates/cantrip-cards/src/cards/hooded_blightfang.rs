use cantrip_api::*;
use cantrip_mechanics::{effects, prevention, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature you control with deathtouch attacks" (CR 508.3a, 702.2): one for each such attacker, deathtouch judged
/// as it attacks (the 2020-06-23 ruling).
fn deathtouch_creature_you_control_attacks(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::creature_you_control_attacks(q, me, event)?;
    let Target::Object(attacker) = fired.subject else { return None };
    q.chars(attacker).keywords.has(Keyword::Deathtouch).then_some(fired)
}

/// "Whenever a creature you control with deathtouch deals damage to a planeswalker" (CR 603.2, 120.3): any damage, combat or
/// not, by a creature permanent, or one as it last existed (CR 109.2, 608.2h); the planeswalker is the trigger's subject.
fn deathtouch_creature_you_control_damages_a_planeswalker(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source: from, target: Target::Object(planeswalker), amount, .. }
            if *amount > 0
                && q.controller(*from) == me.controller
                && prevention::is_a_creature_as_a_source(q, *from)
                && q.chars(*from).keywords.has(Keyword::Deathtouch)
                && q.chars(*planeswalker).is(CardType::Planeswalker) =>
        {
            Fired::about(Target::Object(*planeswalker))
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ATTACKS, deathtouch_creature_you_control_attacks),
            effects::each_opponent_loses_1_life_you_gain_1,
            "Whenever a creature you control with deathtouch attacks, each opponent loses 1 life and you gain 1 life.",
        ),
        triggered(
            when_asked(EventMask::DAMAGE, deathtouch_creature_you_control_damages_a_planeswalker),
            effects::destroy_subject,
            "Whenever a creature you control with deathtouch deals damage to a planeswalker, destroy that planeswalker.",
        ),
    ],
    ..oracle::HOODED_BLIGHTFANG
};
