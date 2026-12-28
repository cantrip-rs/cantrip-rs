use cantrip_api::*;
use cantrip_mechanics::{behold, effects, history, lands, reveal_cost, triggers};
use cantrip_oracle as oracle;

/// "If you revealed a Dragon card or controlled a Dragon as you cast this spell" (CR 603.4, 601.2i): the card revealed is the
/// optional additional cost, paid, whoever controls the spell since (CR 607.2i); the Dragon controlled is the cast's own fact,
/// which only its caster has.
fn revealed_or_controlled_a_dragon(q: &dyn Query, asker: &Asker) -> bool {
    reveal_cost::revealed(q, asker)
        || history::cast_of(q, asker.source).is_some_and(|cast| cast.player == asker.controller && cast.fact != 0)
}

pub static CARD: CardDef = CardDef {
    cast_fact: Some(history::controlled_a_as_cast::<{ lands::sub(Subtype::Dragon) }>),
    optional_cost: Some(OptionalCost::new(reveal_cost::reveal_a_card(behold::dragon, "Dragon card"))),
    labels: &["Cast without revealing", "Reveal a Dragon card from your hand"],
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::draw_a_card,
        "When this creature enters, if you revealed a Dragon card or controlled a Dragon as you cast this spell, draw a card.",
    )
    .condition(revealed_or_controlled_a_dragon)],
    ..oracle::ORATOR_OF_OJUTAI
};
