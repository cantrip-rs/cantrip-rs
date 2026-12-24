use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP.and(SACRIFICE_THIS), effects::exile_all_opponents_graveyards, "{T}, Sacrifice Soul-Guide Lantern: Exile each opponent's graveyard."),
        ability(cost("{1}, {T}").and(SACRIFICE_THIS), |g, item| effects::draw(g, item, 1), "{1}, {T}, Sacrifice Soul-Guide Lantern: Draw a card."),
        triggered(THIS_ENTERS, effects::exile_first_target, "When Soul-Guide Lantern enters, exile target card from a graveyard.")
            .targets(&[targets::CARD_IN_A_GRAVEYARD]),
    ],
    ..oracle::SOUL_GUIDE_LANTERN
};
