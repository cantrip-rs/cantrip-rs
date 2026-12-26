use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_mechanics::statics::{also_a_creature_and_a, base_pt, itself_with_metalcraft};
use cantrip_oracle as oracle;

const TEXT: &str = "Metalcraft \u{2014} This artifact is a 5/5 Golem artifact creature as long as you control three or more artifacts.";

/// Metalcraft (CR 207.2c) on a static ability: while its controller controls three or more artifacts (this one counts), this artifact is a
/// Golem creature in addition to its other types (layer 4, CR 613.1d) with base power and toughness 5/5 (layer 7b, CR 613.4b). Both effects use
/// the one shared condition `itself_with_metalcraft`; the second continues the first (CR 613.1, 613.3).
pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::Type, itself_with_metalcraft, also_a_creature_and_a::<{ lands::sub(Subtype::Golem) }>, TEXT),
        static_ability(Layer::PtSet, itself_with_metalcraft, base_pt::<5, 5>, TEXT).continues(),
    ],
    ..oracle::RUSTED_RELIC
};
