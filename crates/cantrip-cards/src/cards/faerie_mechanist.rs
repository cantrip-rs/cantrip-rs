use cantrip_api::*;
use cantrip_mechanics::library::look_for_an_artifact_rest_on_the_bottom_in_any_order;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        look_for_an_artifact_rest_on_the_bottom_in_any_order::<3>,
        "When this creature enters, look at the top three cards of your library. You may reveal an artifact card from among them and put it into your hand. Put the rest on the bottom of your library in any order.",
    )],
    ..oracle::FAERIE_MECHANIST
};
