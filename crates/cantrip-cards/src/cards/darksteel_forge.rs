use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Artifacts you control have indestructible." (CR 702.12a, 613.1f): every artifact its controller controls, this one too.
    statics: &[static_ability(Layer::Ability, statics::your_artifacts, statics::have_indestructible, "Artifacts you control have indestructible.")],
    ..oracle::DARKSTEEL_FORGE
};
