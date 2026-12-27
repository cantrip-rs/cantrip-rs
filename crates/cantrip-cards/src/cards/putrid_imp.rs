use cantrip_api::*;
use cantrip_mechanics::statics::{itself_with_threshold, plus_pt};
use cantrip_mechanics::{combat, effects};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(discard_cards(1), effects::this_gains_flying, "Discard a card: This creature gains flying until end of turn.")],
    statics: &[static_ability(
        Layer::PtModify,
        itself_with_threshold,
        plus_pt::<1, 1>,
        "Threshold \u{2014} As long as there are seven or more cards in your graveyard, this creature gets +1/+1 and can't block.",
    )],
    block_rules: &[combat::this_cant_block_while_threshold],
    ..oracle::PUTRID_IMP
};
