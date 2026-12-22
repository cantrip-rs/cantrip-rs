use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "When this creature enters, you draw a card and you lose 1 life." (CR 603.6a, 121.1, 119.3)
        triggered(THIS_ENTERS, effects::draw_a_card_and_lose_1_life, "When this creature enters, you draw a card and you lose 1 life."),
        // "{2}{B}{B}: Return this card from your graveyard to your hand." (CR 113.6m): an ability of a card in its owner's graveyard.
        ability(cost("{2}{B}{B}"), effects::return_this_to_hand, "{2}{B}{B}: Return this card from your graveyard to your hand.")
            .from(ZoneKind::Graveyard),
    ],
    // "This creature can't block." (CR 509.1b)
    keywords: Keywords::of(&[Keyword::CantBlock]),
    ..oracle::CLATTERING_AUGUR
};
