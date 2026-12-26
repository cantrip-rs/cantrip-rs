use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "This land enters tapped." (CR 614.1d): the shared tapped entry. "{T}: Add {R}." (CR 605.1a, 305.6) is its only mana ability.
/// Cycling {1}{R} (CR 702.29a): the card is discarded from hand to draw a card.
pub static CARD: CardDef = CardDef {
    enters: Some(cantrip_mechanics::mana::enters_tapped),
    abilities: &[
        mana_ability(TAP, add(Mana::R), "{T}: Add {R}."),
        triggers::cycling(mana("{1}{R}"), "Cycling {1}{R} ({1}{R}, Discard this card: Draw a card.)"),
    ],
    ..oracle::DESERT_OF_THE_FERVENT
};
