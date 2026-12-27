use cantrip_api::*;
use cantrip_mechanics::{lands, reveal_cost};
use cantrip_oracle as oracle;

/// "A Dinosaur card" (CR 205.3m, 612.2): the subtype, read through the words of this card's text.
fn dinosaur_card(q: &dyn Query, asker: &Asker, card: ObjectId) -> bool {
    q.chars(card).has_subtype(q.words(asker.source).subtype(Subtype::Dinosaur))
}

/// "Search your library for a basic land card, put it onto the battlefield tapped, then shuffle." (CR 701.23)
fn migrate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    lands::search_basic_land_to_battlefield(g, item.controller, item.object, true)
}

pub static CARD: CardDef = CardDef {
    // "As an additional cost to cast this spell, reveal a Dinosaur card from your hand or pay {1}." (CR 601.2b, 118.8)
    additional_choice: &[
        ExtraCost { text: "Reveal a Dinosaur card from your hand", cost: reveal_cost::reveal_a_card(dinosaur_card, "Dinosaur card") },
        ExtraCost { text: "Pay {1}", cost: Cost { mana: mana("{1}"), ..Cost::NONE } },
    ],
    spell: spell(&[], migrate),
    ..oracle::THUNDERHERD_MIGRATION
};
