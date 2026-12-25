use cantrip_api::*;
use cantrip_mechanics::{copy, crew, targets};
use cantrip_oracle as oracle;

/// "Whenever this Vehicle becomes crewed for the first time each turn" (CR 702.122, 603.2): a crew ability of it resolved, and none did
/// earlier this turn, the history being as it was just before this event.
fn this_becomes_crewed_for_the_first_time_each_turn(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::BecameCrewed { permanent, .. }
            if *permanent == me.source && q.history().count(EventQuery::kind(EventMask::BECAME_CREWED).object(me.source).this_turn()) == 0 =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

const THIS_BECOMES_CREWED_FOR_THE_FIRST_TIME_EACH_TURN: Trigger =
    when_asked(EventMask::BECAME_CREWED, this_becomes_crewed_for_the_first_time_each_turn).for_the_first_time();

/// "Target nonlegendary creature that crewed it this turn" (CR 115.1, 702.122).
fn nonlegendary_creature_that_crewed_it(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_that_crewed_it_filter(q, asker, t) && (targets::NONLEGENDARY_CREATURE.filter)(q, asker, t)
}

/// "Until end of turn, this Vehicle becomes a copy of target [...], except it's 4/3, it's a Vehicle artifact in addition to its other
/// types, and it has flying" (CR 707.9a-b).
fn become_a_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let vehicle = g.words(item.object).subtype(Subtype::Vehicle);
    let exception = |copied: Copiable| copied.sized(4, 3).with_type(CardType::Artifact).with_subtype(vehicle).with_keyword(Keyword::Flying);
    copy::this_becomes_a_copy_of_target(g, item, exception, Duration::EndOfTurn)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_BECOMES_CREWED_FOR_THE_FIRST_TIME_EACH_TURN,
            become_a_copy,
            "Whenever this Vehicle becomes crewed for the first time each turn, until end of turn, this Vehicle becomes a copy of target nonlegendary creature that crewed it this turn, except it's 4/3, it's a Vehicle artifact in addition to its other types, and it has flying.",
        )
        .targets(&[target(nonlegendary_creature_that_crewed_it)]),
        crew::crew(1, "Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes an artifact creature until end of turn.)"),
    ],
    ..oracle::MINDLINK_MECH
};
