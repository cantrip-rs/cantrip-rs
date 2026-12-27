use cantrip_api::pay::{Act, Does, PayPart, PayParts, PayRule, Take, Zones};
use cantrip_api::*;
use cantrip_mechanics::library::put_on_owners_libraries;
use cantrip_mechanics::{effects, you_have_threshold};
use cantrip_oracle as oracle;

/// "Put three cards from your graveyard on the bottom of your library" as a part of a cost (CR 118.3, 602.2b): the payer's cards in
/// their graveyard, other than the source, chosen as the cost is paid, and put on the bottom of the library together, in the order
/// their owner arranges them (CR 401.4). Only this card prints it, so its payment is a `PayRule` in this file (`ability.rs`: a payment
/// one card alone prints).
static PUT_FROM_GRAVEYARD_ON_BOTTOM: PayRule = PayRule {
    does: Does::new(Act::Remove, Zones::GRAVEYARD, Zones::LIBRARY).counting().adding(),
    takes: |q, p| Take { from: p.graveyard(q), rule: p.exactly(p.n), slots: Vec::new() },
    pay: |g, p, chosen| {
        put_on_owners_libraries(g, p.asker.source, chosen, LibraryPlace::Bottom)?;
        Ok(Some(chosen.to_vec()))
    },
    words: |_, p| format!("Put {} from your graveyard on the bottom of your library", p.n),
    ..PayRule::NOTHING
};

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        Cost { parts: PayParts::of(PayPart::new(&PUT_FROM_GRAVEYARD_ON_BOTTOM, 3)), ..Cost::NONE },
        effects::this_gets::<3, 3>,
        "Threshold \u{2014} Put three cards from your graveyard on the bottom of your library: This creature gets +3/+3 until end of turn. Activate only once each turn and only if there are seven or more cards in your graveyard.",
    )
    .condition(you_have_threshold)
    .once_each_turn()],
    ..oracle::BATTLEFIELD_SCROUNGER
};
