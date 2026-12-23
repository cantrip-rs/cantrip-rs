use cantrip_api::*;
use cantrip_mechanics::{effects, evoke, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    ways: &[evoke::way(Cost::mana(mana("{R}")), "Evoke {R}")],
    abilities: &[
        evoke::sacrifice_trigger("When Ingot Chewer enters, if its evoke cost was paid, its controller sacrifices it."),
        triggered(THIS_ENTERS, effects::destroy_first_target, "When this creature enters, destroy target artifact.")
            .targets(&[targets::ARTIFACT]),
    ],
    ..oracle::INGOT_CHEWER
};
