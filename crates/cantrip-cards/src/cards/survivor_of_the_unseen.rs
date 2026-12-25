use cantrip_api::*;
use cantrip_mechanics::{cumulative_upkeep, cumulative_upkeep::Payment, effects};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        cumulative_upkeep!(
            Payment::Mana(mana("{2}")),
            "Cumulative upkeep {2} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)"
        ),
        ability(TAP, effects::draw_two_then_put_a_card_on_top, "{T}: Draw two cards, then put a card from your hand on top of your library."),
    ],
    ..oracle::SURVIVOR_OF_THE_UNSEEN
};
