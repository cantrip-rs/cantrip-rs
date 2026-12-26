use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::LANDFALL};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on this creature. It gains flying until end of turn." (CR 122.1, 611.2a): the counter, then the keyword,
/// both for the source; neither does anything if it has left the battlefield by then (CR 400.7).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        LANDFALL,
        effects::plus_one_counters_on_this_that_gains_until_end_of_turn::<1, { Keywords::of(&[Keyword::Flying]).0 }>,
        "Landfall \u{2014} Whenever a land you control enters, put a +1/+1 counter on this creature. It gains flying until end of turn.",
    )],
    ..oracle::FEARLESS_FLEDGLING
};
