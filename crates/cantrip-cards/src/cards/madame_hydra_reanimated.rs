use cantrip_api::*;
use cantrip_mechanics::statics::{itself, plus_one_per_card_type_in_your_graveyard};
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        itself,
        plus_one_per_card_type_in_your_graveyard::<{ CardType::Creature as u8 }>,
        "Madame Hydra gets +1/+1 for each creature card in your graveyard.",
    )],
    abilities: &[triggered(
        triggers::THIS_ENTERS_OR_ATTACKS,
        effects::you_mill::<2>,
        "Whenever Madame Hydra enters or attacks, mill two cards.",
    )],
    ..oracle::MADAME_HYDRA_REANIMATED
};
