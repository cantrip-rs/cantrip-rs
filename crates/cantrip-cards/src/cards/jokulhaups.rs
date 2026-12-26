use cantrip_api::*;
use cantrip_mechanics::effects::destroy_all_artifacts_creatures_and_lands_no_regen;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], destroy_all_artifacts_creatures_and_lands_no_regen),
    ..oracle::JOKULHAUPS
};
