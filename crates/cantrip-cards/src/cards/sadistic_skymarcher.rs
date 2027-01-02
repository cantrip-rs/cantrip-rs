use cantrip_api::*;
use cantrip_mechanics::reveal_cost;
use cantrip_oracle as oracle;

/// "A Vampire card" (CR 205.3m, 612.2): the subtype, read through the words of this card's text.
fn vampire_card(q: &dyn Query, asker: &Asker, card: ObjectId) -> bool {
    q.chars(card).has_subtype(q.words(asker.source).subtype(Subtype::Vampire))
}

pub static CARD: CardDef = CardDef {
    // "As an additional cost to cast this spell, reveal a Vampire card from your hand or pay {1}." (CR 601.2b, 118.8)
    additional_choice: &[
        ExtraCost { text: "Reveal a Vampire card from your hand", cost: reveal_cost::reveal_a_card(vampire_card, "Vampire card") },
        ExtraCost { text: "Pay {1}", cost: Cost { mana: mana("{1}"), ..Cost::NONE } },
    ],
    ..oracle::SADISTIC_SKYMARCHER
};
