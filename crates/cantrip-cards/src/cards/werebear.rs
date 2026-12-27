use cantrip_api::*;
use cantrip_mechanics::statics::{itself_with_threshold, plus_pt};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(TAP, add(Mana::G), "{T}: Add {G}.")],
    statics: &[static_ability(
        Layer::PtModify,
        itself_with_threshold,
        plus_pt::<3, 3>,
        "Threshold \u{2014} This creature gets +3/+3 as long as there are seven or more cards in your graveyard.",
    )],
    ..oracle::WEREBEAR
};
