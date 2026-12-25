use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "Hellbent — This creature gets +2/+1 as long as you have no cards in hand." (CR 613.4c, 402.1): the test reads the hand of
/// this creature's controller as the layers are applied, through the shared `itself_while_no_cards_in_hand`.
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        statics::itself_while_no_cards_in_hand,
        statics::plus_pt::<2, 1>,
        "Hellbent \u{2014} This creature gets +2/+1 as long as you have no cards in hand.",
    )],
    ..oracle::DEMONS_JESTER
};
