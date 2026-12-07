use cantrip_api::*;
use cantrip_mechanics::{dredge::dredge, mana};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "This land enters tapped."
    enters: Some(mana::enters_tapped),
    // "{T}: Add {B}."
    abilities: &[mana_ability(TAP, add(Mana::B), "{T}: Add {B}.")],
    // "Dredge 2 (If you would draw a card, you may mill two cards instead. If you do, return this card from your graveyard
    // to your hand.)" (CR 702.52)
    replacements: &[dredge::<2>()],
    ..oracle::DAKMOR_SALVAGE
};
