use cantrip_api::*;
use cantrip_mechanics::{effects, lands, the_ring, triggers};
use cantrip_oracle as oracle;

/// Deathtouch is a core keyword. "A deck can have up to nine cards named Nazgûl" is a deck-construction rule, not an ability:
/// the deck rules read it from the Oracle text, and it is no line of code here.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, the_ring::the_ring_tempts_you, "When this creature enters, the Ring tempts you."),
        triggered(
            the_ring::RING_TEMPTS_YOU,
            effects::plus_one_counter_on_each_of_subtype_you_control::<{ lands::sub(Subtype::Wraith) }>,
            "Whenever the Ring tempts you, put a +1/+1 counter on each Wraith you control.",
        ),
    ],
    ..oracle::NAZG_L
};
