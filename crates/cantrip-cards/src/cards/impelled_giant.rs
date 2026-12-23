use cantrip_api::*;
use cantrip_mechanics::{another_untapped_creature_you_control, effects};
use cantrip_oracle as oracle;

/// "An untapped red creature you control other than this creature": the color word is read through this creature's own text (CR 612.2).
fn another_untapped_red_creature_you_control(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    another_untapped_creature_you_control(q, asker, id) && q.chars(id).colors.has(q.words(asker.source).color(Color::Red))
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        // Tapping a creature this way is no {T} cost, so one that came under your control this turn may be tapped (CR 302.6).
        tap_untapped(1, another_untapped_red_creature_you_control),
        effects::this_gets_plus_x_plus_0_for_the_cost_creatures_power,
        "Tap an untapped red creature you control other than this creature: This creature gets +X/+0 until end of turn, where X is the power of the creature tapped this way.",
    )],
    ..oracle::IMPELLED_GIANT
};
