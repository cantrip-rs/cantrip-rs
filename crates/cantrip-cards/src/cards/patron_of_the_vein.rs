use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature an opponent controls dies" (CR 700.4, 603.10a): the ability is about that creature, from which "it" finds
/// the card it became.
fn opponents_creature_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::dying_under_an_opponent(q, me, event, |q, id| q.chars(id).is(CardType::Creature))
}

/// "Exile it and put a +1/+1 counter on each Vampire you control." (CR 400.7e, 701.13a, 122.1): the card is exiled if it is still in
/// the graveyard it went to (a token is not there), and the counters go on whether or not it was (the ruling).
fn exile_it_and_counter_each_vampire(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(creature) = item.subject {
        let cards = g.found_all_after_move(creature);
        g.exile_all(&cards);
    }
    effects::plus_one_counter_on_each_of_subtype_you_control::<{ lands::sub(Subtype::Vampire) }>(g, item)
}

/// Flying is in the content JSON.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::destroy_first_target, "When this creature enters, destroy target creature an opponent controls.")
            .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS]),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, opponents_creature_dies),
            exile_it_and_counter_each_vampire,
            "Whenever a creature an opponent controls dies, exile it and put a +1/+1 counter on each Vampire you control.",
        ),
    ],
    ..oracle::PATRON_OF_THE_VEIN
};
