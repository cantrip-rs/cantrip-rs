use cantrip_api::pay::{chosen, Act, Does, PayPart, PayParts, PayRule, Zones};
use cantrip_api::*;
use cantrip_mechanics::{behold, effects, triggers};
use cantrip_oracle as oracle;

/// "Reveal a Merfolk card from your hand" as a part of a cost (CR 118.3, 701.20a): a card that is in the hand as the cost is paid, the
/// spell being cast already on the stack (CR 601.2a), so it can't reveal itself. Nothing moves. Unlike behold (CR 701.4a), a permanent
/// can't be chosen.
static REVEAL_FROM_HAND: PayRule = PayRule {
    does: Does::new(Act::Nothing, Zones::HAND, Zones::NONE),
    takes: chosen::of_hand,
    pay: |g, p, chosen| {
        g.reveal(p.payer(), chosen);
        Ok(Some(chosen.to_vec()))
    },
    words: |_, p| format!("Reveal {} {} from your hand", p.n, p.called()),
    told: Some((CostPaymentKind::Reveal, Purpose::Reveal)),
    ..PayRule::NOTHING
};

pub static CARD: CardDef = CardDef {
    additional_choice: &[
        ExtraCost {
            text: "Reveal a Merfolk card from your hand",
            cost: Cost { parts: PayParts::of(PayPart { filter: Some(behold::merfolk), called: "Merfolk card", ..PayPart::new(&REVEAL_FROM_HAND, 1) }), ..Cost::NONE },
        },
        ExtraCost { text: "Pay {3}", cost: Cost { mana: mana("{3}"), ..Cost::NONE } },
    ],
    abilities: &[triggered(triggers::THIS_ENTERS, |g, item| effects::draw(g, item, 1), "When this creature enters, draw a card.")],
    ..oracle::SILVERGILL_ADEPT
};
