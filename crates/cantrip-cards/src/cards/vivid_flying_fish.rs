use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, statics::itself_while_attacking, statics::have_flying, "This creature has flying as long as it's attacking.")],
    ..oracle::VIVID_FLYING_FISH
};
