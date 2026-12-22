use cantrip_api::*;
use cantrip_mechanics::{effects, sunburst, targets};
use cantrip_oracle as oracle;

/// "Sunburst (This creature enters with a +1/+1 counter on it for each color of mana spent to cast it.)" (CR 702.44a): `sunburst::enters`.
/// "{4}, {T}, Remove a +1/+1 counter from this creature: Destroy target creature." (CR 602.2, 122.1): the tap and the counter are costs.
/// "{2}, Remove a +1/+1 counter from this creature: Return this creature to its owner's hand." (CR 400.7): the creature leaves the battlefield.
pub static CARD: CardDef = CardDef {
    enters: Some(sunburst::enters),
    abilities: &[
        ability(
            cost("{4}").and(TAP).and(remove_counters(CounterKind::PlusOne, 1)),
            effects::destroy_first_target,
            "{4}, {T}, Remove a +1/+1 counter from this creature: Destroy target creature.",
        )
        .targets(&[targets::CREATURE]),
        ability(
            cost("{2}").and(remove_counters(CounterKind::PlusOne, 1)),
            effects::return_this_to_hand,
            "{2}, Remove a +1/+1 counter from this creature: Return this creature to its owner's hand.",
        ),
    ],
    ..oracle::SUNCRUSHER
};
