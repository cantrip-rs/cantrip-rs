use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::statics::{artifact_too, nonartifact_creatures, plus_pt, your_creatures_with_plus_one_counters};
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// The type is added in layer 4 (CR 613.1d) and the -1/-1 judged in layer 7c (CR 613.4c), so a creature the counters make an
/// artifact is spared.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::plus_one_counter_on_each_creature_you_control,
        "When this enchantment enters, put a +1/+1 counter on each creature you control.",
    )],
    statics: &[
        static_ability(
            Layer::Type,
            your_creatures_with_plus_one_counters,
            artifact_too,
            "Creatures you control with +1/+1 counters on them are artifacts in addition to their other types.",
        ),
        static_ability(Layer::PtModify, nonartifact_creatures, plus_pt::<-1, -1>, "Nonartifact creatures get -1/-1."),
    ],
    ..oracle::THE_FLESH_IS_WEAK
};
