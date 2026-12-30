use cantrip_api::*;
use cantrip_mechanics::lands::sub;
use cantrip_mechanics::statics::{also_a, base_pt, commander_creatures_you_own};
use cantrip_oracle as oracle;

/// "Commander creatures you own have base power and toughness 10/10 and are Giants in addition to their other types."
/// (CR 903.3, 613.1d, 613.4b): the type in layer 4, the base power and toughness in layer 7b, counters and pumps above it. One effect
/// in two layers (CR 613.6).
pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(
            Layer::Type,
            commander_creatures_you_own,
            also_a::<{ sub(Subtype::Giant) }>,
            "Commander creatures you own are Giants in addition to their other types.",
        ),
        static_ability(Layer::PtSet, commander_creatures_you_own, base_pt::<10, 10>, "Commander creatures you own have base power and toughness 10/10.").continues(),
    ],
    ..oracle::RAISED_BY_GIANTS
};
