use cantrip_api::*;
use cantrip_mechanics::typecycling;
use cantrip_mechanics::triggers::THIS_ENTERS_OR_DIES;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS_OR_DIES, effects::gain_life_amount::<2>, "When this creature enters or dies, you gain 2 life."),
        typecycling::basic_landcycling(mana("{2}"), "Basic landcycling {2}"),
    ],
    ..oracle::APEX_WITCHSTALKER
};
