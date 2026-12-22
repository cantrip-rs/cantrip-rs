use cantrip_api::*;
use cantrip_mechanics::statics::itself;
use cantrip_mechanics::statics::plus_one_per_card_type_in_your_graveyard;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::PtModify, itself, plus_one_per_card_type_in_your_graveyard::<{ CardType::Creature as u8 }>, "This creature gets +1/+1 for each creature card in your graveyard."),
    ],
    ..oracle::LILIANAS_ELITE
};
