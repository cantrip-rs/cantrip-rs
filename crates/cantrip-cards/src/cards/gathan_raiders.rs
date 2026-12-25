use cantrip_api::*;
use cantrip_mechanics::{morph, statics};
use cantrip_oracle as oracle;

/// "Hellbent — This creature gets +2/+2 as long as you have no cards in hand." (CR 613.4c). Its morph cost is "Discard a card"
/// (CR 702.37), so the face-down turn-up is paid by discarding any card.
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        statics::itself_while_no_cards_in_hand,
        statics::plus_pt::<2, 2>,
        "Hellbent \u{2014} This creature gets +2/+2 as long as you have no cards in hand.",
    )],
    ways: &[morph::way(discard_cards(1), "Morph\u{2014}Discard a card.")],
    ..oracle::GATHAN_RAIDERS
};
