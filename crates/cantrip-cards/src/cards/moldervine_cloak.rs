use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, dredge::dredge, statics, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[static_ability(Layer::PtModify, attached_object, statics::plus_pt::<3, 3>, "Enchanted creature gets +3/+3.")],
    // "Dredge 2 (If you would draw a card, you may mill two cards instead. If you do, return this card from your graveyard to
    // your hand.)" (CR 702.52)
    replacements: &[dredge::<2>()],
    ..oracle::MOLDERVINE_CLOAK
};
