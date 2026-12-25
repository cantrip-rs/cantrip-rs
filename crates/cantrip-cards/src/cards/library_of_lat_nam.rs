use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, library};
use cantrip_oracle as oracle;

/// "An opponent chooses one -" (CR 700.2e): as the spell is cast, the opponent being one of your choice.
static MODAL: ModalDef = modes(&[
    // The turn's upkeep after this one, whoever's turn it is (CR 603.7); the ability is this card's delayed one.
    mode(delayed::draw_at_next_turns_upkeep, "You draw three cards at the beginning of the next turn's upkeep."),
    mode(library::search_for_a_card_to_hand, "You search your library for a card, put that card into your hand, then shuffle."),
])
.an_opponent_chooses();

pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    delayed: &[delayed_trigger(|g, item| effects::draw(g, item, 3), "Draw three cards at the beginning of the next turn's upkeep.")],
    ..oracle::LIBRARY_OF_LAT_NAM
};
