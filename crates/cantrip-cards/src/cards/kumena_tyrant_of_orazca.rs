use cantrip_api::*;
use cantrip_mechanics::{effects, lands, untapped_subtype_you_control};
use cantrip_oracle as oracle;

/// "Another untapped Merfolk you control" (CR 701.26a): an untapped Merfolk under the asker's control other than the ability's own
/// source. Kumena's first cost taps one such Merfolk, so Kumena cannot pay for herself there; her other costs may tap her.
fn another_untapped_merfolk_you_control(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    id != asker.source && untapped_subtype_you_control::<{ lands::sub(Subtype::Merfolk) }>(q, asker, id)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            tap_untapped(1, another_untapped_merfolk_you_control),
            effects::this_cant_be_blocked_this_turn,
            "Tap another untapped Merfolk you control: Kumena can't be blocked this turn.",
        ),
        ability(
            tap_untapped(3, untapped_subtype_you_control::<{ lands::sub(Subtype::Merfolk) }>),
            |g, item| effects::draw(g, item, 1),
            "Tap three untapped Merfolk you control: Draw a card.",
        ),
        ability(
            tap_untapped(5, untapped_subtype_you_control::<{ lands::sub(Subtype::Merfolk) }>),
            effects::plus_one_counter_on_each_of_subtype_you_control::<{ lands::sub(Subtype::Merfolk) }>,
            "Tap five untapped Merfolk you control: Put a +1/+1 counter on each Merfolk you control.",
        ),
    ],
    ..oracle::KUMENA_TYRANT_OF_ORAZCA
};
