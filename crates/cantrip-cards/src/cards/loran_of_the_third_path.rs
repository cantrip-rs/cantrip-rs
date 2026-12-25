use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::destroy_first_target, "When Loran enters, destroy up to one target artifact or enchantment.")
            .targets(&[targets::ARTIFACT_OR_ENCHANTMENT.between(0, 1)]),
        ability(TAP, effects::you_and_first_target_player_each_draw::<1>, "{T}: You and target opponent each draw a card.")
            .targets(&[targets::OPPONENT]),
    ],
    ..oracle::LORAN_OF_THE_THIRD_PATH
};
