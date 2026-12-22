use cantrip_api::*;
use cantrip_mechanics::effects::plus_one_counter_on_this;
use cantrip_mechanics::{lands, library, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, you may search your library for a Merfolk card, reveal it, then shuffle and put that card on top."
/// (CR 701.23): `library::may_search_for_a_merfolk_card_to_top`, shared with Merrow Harbinger. "Merfolk" is read through this card's own
/// words, so Artificial Evolution's change to the text changes the search.
///
/// "Whenever another Merfolk you control enters, put a +1/+1 counter on this creature." (CR 603.6a): the counter is on the
/// creature itself, and "another" leaves out the creature entering.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, library::may_search_for_a_merfolk_card_to_top, "When this creature enters, you may search your library for a Merfolk card, reveal it, then shuffle and put that card on top."),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::another_of_subtype_you_control_enters::<{ lands::sub(Subtype::Merfolk) }>),
            plus_one_counter_on_this,
            "Whenever another Merfolk you control enters, put a +1/+1 counter on this creature.",
        ),
    ],
    ..oracle::FORERUNNER_OF_THE_HERALDS
};
