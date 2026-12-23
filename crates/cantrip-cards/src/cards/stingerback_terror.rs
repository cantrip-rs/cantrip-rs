use cantrip_api::*;
use cantrip_mechanics::plot::plot;
use cantrip_mechanics::statics::{itself, minus_one_minus_one_per_card_in_your_hand};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::PtModify, itself, minus_one_minus_one_per_card_in_your_hand, "This creature gets -1/-1 for each card in your hand.")],
    abilities: &[plot(
        mana("{2}{R}"),
        "Plot {2}{R} (You may pay {2}{R} and exile this card from your hand. Cast it as a sorcery on a later turn without paying its mana cost. Plot only as a sorcery.)",
    )],
    ..oracle::STINGERBACK_TERROR
};
