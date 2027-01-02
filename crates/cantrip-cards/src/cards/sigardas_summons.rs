use cantrip_api::*;
use cantrip_mechanics::statics::{also_a, base_pt, have_flying, your_creatures_with_plus_one_counters};
use cantrip_mechanics::lands;
use cantrip_oracle as oracle;

/// "Creatures you control with +1/+1 counters on them have base power and toughness 4/4, have flying, and are Angels in addition
/// to their other types." (CR 613.1d, 613.1f, 613.4b, 613.6): one effect in three layers, Angels in layer 4, flying in layer 6
/// and the base 4/4 in layer 7b, for the creatures the first layer took in. The counters apply in layer 7c, over the 4/4.
pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(
            Layer::Type,
            your_creatures_with_plus_one_counters,
            also_a::<{ lands::sub(Subtype::Angel) }>,
            "Creatures you control with +1/+1 counters on them have base power and toughness 4/4, have flying, and are Angels in addition to their other types.",
        ),
        static_ability(
            Layer::Ability,
            your_creatures_with_plus_one_counters,
            have_flying,
            "Creatures you control with +1/+1 counters on them have base power and toughness 4/4, have flying, and are Angels in addition to their other types.",
        )
        .continues(),
        static_ability(
            Layer::PtSet,
            your_creatures_with_plus_one_counters,
            base_pt::<4, 4>,
            "Creatures you control with +1/+1 counters on them have base power and toughness 4/4, have flying, and are Angels in addition to their other types.",
        )
        .continues(),
    ],
    ..oracle::SIGARDAS_SUMMONS
};
