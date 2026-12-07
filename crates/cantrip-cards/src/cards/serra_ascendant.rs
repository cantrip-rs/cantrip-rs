use cantrip_api::*;
use cantrip_mechanics::statics::{have_flying, itself_with_life_at_least, plus_pt};
use cantrip_oracle as oracle;

/// "As long as you have 30 or more life, this creature gets +5/+5 and has flying." The P/T change (CR 613.4c) and the
/// keyword (CR 613.1f) are two layers of one ability; each is asked again whenever characteristics are computed, so both
/// end the moment the total drops below 30. Lifelink is the core keyword.
pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::PtModify, itself_with_life_at_least::<30>, plus_pt::<5, 5>, "As long as you have 30 or more life, this creature gets +5/+5."),
        static_ability(Layer::Ability, itself_with_life_at_least::<30>, have_flying, "As long as you have 30 or more life, this creature has flying."),
    ],
    ..oracle::SERRA_ASCENDANT
};
