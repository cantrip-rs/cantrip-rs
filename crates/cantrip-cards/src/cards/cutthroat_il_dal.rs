use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "Hellbent — This creature has shadow as long as you have no cards in hand." (CR 613.1f, 702.28): the shared
/// `itself_while_no_cards_in_hand` test, granting shadow in layer 6.
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        statics::itself_while_no_cards_in_hand,
        statics::have_shadow,
        "Hellbent \u{2014} This creature has shadow as long as you have no cards in hand.",
    )],
    ..oracle::CUTTHROAT_IL_DAL
};
