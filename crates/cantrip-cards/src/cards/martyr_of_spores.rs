use cantrip_api::*;
use cantrip_mechanics::{effects, reveal_cost::reveal_x_cards, targets};
use cantrip_oracle as oracle;

/// "Green cards from your hand" (CR 105.2): the color word is read through this creature's own text (CR 612.2).
fn green_card(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).colors.has(q.words(asker.source).color(Color::Green))
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}").and(reveal_x_cards(green_card, "green cards")).and(SACRIFICE_THIS),
        effects::target_creature_gets_x_times::<1, 1>,
        "{1}, Reveal X green cards from your hand, Sacrifice this creature: Target creature gets +X/+X until end of turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::MARTYR_OF_SPORES
};
