//! "As an additional cost to cast this spell, reveal a [quality] card from your hand" (CR 118.8, 601.2h): a cost that is a card
//! shown and nothing else. Induce Despair prints it with a creature card, the Lorwyn Adepts ("reveal a Merfolk card from your
//! hand or pay {3}", Silvergill Adept) as one side of a choice, and Draconic Roar ("you may reveal a Dragon card from your
//! hand") as an optional cost. "Reveal X red cards from your hand" (Martyr of Ashes and the other Coldsnap Martyrs) shows as many as
//! the X announced. Beholding (`behold`) also takes a permanent, which this never does.

use cantrip_api::pay::{chosen, Act, Does, PayPart, PayParts, PayRule, Take, Zones};
use cantrip_api::*;
use crate::select;

/// Reveals N cards of the payer's hand that pass the part's filter, the spell being cast apart (CR 601.2a). The whole hand is
/// shown in the question. With X as its number (`reveal_x_cards`), X is announced with the activation, up to the cards there are to
/// reveal (`most`, CR 107.3a, 601.2b). The cards chosen are revealed as the cost is paid and stay in the hand (CR 701.20a, 701.20b); they
/// are the part's receipt (`History::spell_cost_objects`).
static REVEAL_FROM_HAND: PayRule = PayRule {
    does: Does::new(Act::Nothing, Zones::HAND, Zones::NONE).counting(),
    takes: |q, p| {
        let take = chosen::of_hand(q, p);
        Take { rule: take.rule.called(p.called()), ..take }
    },
    pay: |g, p, chosen| {
        g.reveal(p.payer(), chosen);
        Ok(Some(chosen.to_vec()))
    },
    words: |_, p| format!("Reveal {} {} from your hand", p.n, p.called()),
    governs: "the number of cards you reveal",
    most: PayRule::COUNTS,
    told: Some((CostPaymentKind::Reveal, Purpose::Reveal)),
    ..PayRule::NOTHING
};

/// "Reveal X [quality] cards from your hand" as an activation cost: `reveal_a_card` with the X announced as its number, any
/// number from zero to as many such cards as the hand has. `quality` calls them in the question ("red cards"). Martyr of
/// Ashes prints it.
pub const fn reveal_x_cards(filter: ObjectFilter, quality: &'static str) -> Cost {
    let part = PayPart { x: true, filter: Some(filter), called: quality, ..PayPart::new(&REVEAL_FROM_HAND, 0) };
    Cost { parts: PayParts::of(part), ..Cost::NONE }
}

/// "Reveal a [quality] card from your hand" as a cost: `filter` says which cards have the quality, `quality` calls them in the
/// question ("creature card"). Induce Despair prints it.
pub const fn reveal_a_card(filter: ObjectFilter, quality: &'static str) -> Cost {
    let part = PayPart { filter: Some(filter), called: quality, ..PayPart::new(&REVEAL_FROM_HAND, 1) };
    Cost { parts: PayParts::of(part), ..Cost::NONE }
}

/// "If you revealed a [quality] card [as you cast this spell]" of the permanent `asker` is about, whose spell had `reveal_a_card` as its
/// optional additional cost: whether that cost was paid, and nothing else (CR 607.2i, 400.7d). So a copy of the spell has it when
/// the original did (CR 707.10, the rulings), and so does a spell another player has taken control of; a permanent that was
/// never cast has not. Orator of Ojutai and Scaleguard Sentinels print it.
pub fn revealed(q: &dyn Query, asker: &Asker) -> bool {
    q.obj(asker.source).paid > 0
}

/// "Reveal N cards from your hand that [a rule of the cards together]" as a cost (CR 602.2b, 601.2h): `rule` is the set rule every
/// card chosen must keep with the others (`PayPart::together`), and a hand with no such N cards can't pay (CR 118.3). Illuminated
/// Folio prints it with two cards that share a color.
pub const fn reveal_cards_together(n: u32, rule: &'static select::Part) -> Cost {
    let part = PayPart { together: Some(rule), called: "cards", ..PayPart::new(&REVEAL_FROM_HAND, n) };
    Cost { parts: PayParts::of(part), ..Cost::NONE }
}
