use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "One or more other creatures you control enter ..." (CR 603.6a): Celes entering is never among them.
fn another_creature_enters_from_or_cast_from_a_graveyard(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, .. } if *new != me.source => triggers::creature_you_control_enters_from_or_cast_from_a_graveyard(q, me, event),
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            effects::discard_any_number_then_draw_that_many_plus_one,
            "When Celes enters, discard any number of cards, then draw that many cards plus one.",
        ),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, another_creature_enters_from_or_cast_from_a_graveyard),
            effects::plus_one_counter_on_each_creature_you_control,
            "Whenever one or more other creatures you control enter, if one or more of them entered from a graveyard or was cast from a graveyard, put a +1/+1 counter on each creature you control.",
        )
        .once_per_batch(),
    ],
    ..oracle::CELES_RUNE_KNIGHT
};
