use cantrip_api::*;
use cantrip_mechanics::statics::{plus_pt, your_creature_tokens};
use cantrip_oracle as oracle;

/// "Creature tokens you control get +1/+1." (CR 111.4, 613.4c): the tokens the earlier layers left creatures, under the
/// source's controller's control, whoever made them (`statics::your_creature_tokens`).
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::PtModify, your_creature_tokens, plus_pt::<1, 1>, "Creature tokens you control get +1/+1.")],
    ..oracle::PHANTOM_GENERAL
};
