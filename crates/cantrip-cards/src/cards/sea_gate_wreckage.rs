use cantrip_api::*;
use cantrip_mechanics::{effects, you_have_no_cards_in_hand};
use cantrip_oracle as oracle;

/// "{2}{C}, {T}: Draw a card. Activate only if you have no cards in hand." (CR 602.5b): the hand is read only as the ability is
/// activated (the ruling), so two of them activated with no cards draw a card each.
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(cost("{2}{C}, {T}"), |g, item| effects::draw(g, item, 1), "{2}{C}, {T}: Draw a card. Activate only if you have no cards in hand.")
            .condition(you_have_no_cards_in_hand),
    ],
    ..oracle::SEA_GATE_WRECKAGE
};
