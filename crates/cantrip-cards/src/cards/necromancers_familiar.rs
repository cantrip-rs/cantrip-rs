use cantrip_api::*;
use cantrip_mechanics::{effects, statics};
use cantrip_oracle as oracle;

/// "Hellbent — This creature has lifelink as long as you have no cards in hand." (CR 702.15, 613.1f).
/// "{B}, Discard a card: This creature gains indestructible until end of turn. Tap it." (CR 702.12b).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{B}").and(discard_cards(1)),
        effects::this_gains_indestructible_then_tap,
        "{B}, Discard a card: This creature gains indestructible until end of turn. Tap it.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        statics::itself_while_no_cards_in_hand,
        statics::have_lifelink,
        "Hellbent \u{2014} This creature has lifelink as long as you have no cards in hand.",
    )],
    ..oracle::NECROMANCERS_FAMILIAR
};
