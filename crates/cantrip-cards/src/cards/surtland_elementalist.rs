use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ATTACKS;
use cantrip_mechanics::{choose, reveal_cost};
use cantrip_oracle as oracle;

/// "A Giant card" (CR 205.3m, 612.2): the subtype, read through the words of this card's text.
fn giant_card(q: &dyn Query, asker: &Asker, card: ObjectId) -> bool {
    q.chars(card).has_subtype(q.words(asker.source).subtype(Subtype::Giant))
}

pub static CARD: CardDef = CardDef {
    // "As an additional cost to cast this spell, reveal a Giant card from your hand or pay {2}." (CR 601.2b, 118.8)
    additional_choice: &[
        ExtraCost { text: "Reveal a Giant card from your hand", cost: reveal_cost::reveal_a_card(giant_card, "Giant card") },
        ExtraCost { text: "Pay {2}", cost: Cost { mana: mana("{2}"), ..Cost::NONE } },
    ],
    abilities: &[triggered(
        THIS_ATTACKS,
        choose::may_cast_instant_or_sorcery_from_hand_free,
        "Whenever this creature attacks, you may cast an instant or sorcery spell from your hand without paying its mana cost.",
    )],
    ..oracle::SURTLAND_ELEMENTALIST
};
