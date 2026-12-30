use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Activate only if this creature is attacking" (CR 602.5b): asked as the ability is activated, and not again as it resolves.
fn this_is_attacking(q: &dyn Query, asker: &Asker) -> bool {
    q.is_attacking(asker.source)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOU_DISCARD,
            effects::damage_each_opponent_n::<1>,
            "Whenever you discard a card, this creature deals 1 damage to each opponent.",
        ),
        ability(
            cost("{1}{R}").and(discard_cards(1)),
            effects::draw_a_card,
            "{1}{R}, Discard a card: Draw a card. Activate only if this creature is attacking.",
        )
        .condition(this_is_attacking),
    ],
    ..oracle::GLINT_HORN_BUCCANEER
};
