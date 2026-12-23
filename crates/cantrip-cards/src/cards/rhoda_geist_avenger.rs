use cantrip_api::*;
use cantrip_mechanics::{effects, partner_with};
use cantrip_oracle as oracle;

/// "Whenever a creature an opponent controls becomes tapped, if it isn't being declared as an attacker" (CR 603.2, 701.26a): the
/// attackers are tapped as they are declared (CR 508.1f), before they are attacking creatures (CR 508.1k), and one with vigilance
/// may be tapped for mana as the costs to attack are paid (CR 508.1i). A creature tapped for enlist is not itself an attacker (CR
/// 702.154a), and an attacker tapped later in combat is no longer being declared. What the creature was doing as it was tapped can't
/// change by the time the ability resolves, so the "if" is asked once.
fn opponents_creature_becomes_tapped_other_than_as_a_declared_attacker(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Tapped { permanent, .. }
            if q.chars(*permanent).is(CardType::Creature)
                && q.controller(*permanent) != me.controller
                && !q.is_being_declared_as_attacker(*permanent) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        partner_with!(
            "Timin, Youthful Geist",
            "Partner with Timin, Youthful Geist (When this creature enters, target player may put Timin into their hand from their library, then shuffle.)"
        ),
        triggered(
            when_asked(EventMask::TAPPED, opponents_creature_becomes_tapped_other_than_as_a_declared_attacker),
            effects::plus_one_counter_on_this,
            "Whenever a creature an opponent controls becomes tapped, if it isn't being declared as an attacker, put a +1/+1 counter on Rhoda.",
        ),
    ],
    ..oracle::RHODA_GEIST_AVENGER
};
