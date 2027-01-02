use cantrip_api::*;
use cantrip_mechanics::{effects, forecast, target_creature_becomes_chosen_colors, targets};
use cantrip_oracle as oracle;

/// "Target monocolored creature" (CR 105.2a, 115.1): a creature that is exactly one color, whoever controls it; a colorless or a
/// multicolored one is not.
fn monocolored_creature(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_filter(q, asker, t) && matches!(t, Target::Object(id) if q.chars(id).colors.is_monocolored())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(monocolored_creature)], effects::gain_control_of_target),
    abilities: &[forecast::ability(
        "Forecast \u{2014} {1}{U}, Reveal this card from your hand: Target creature becomes the color or colors of your choice until end of turn. (Activate only during your upkeep and only once each turn.)",
        cost("{1}{U}"),
        &[targets::CREATURE],
        target_creature_becomes_chosen_colors,
    )],
    labels: &["White", "Blue", "Black", "Red", "Green"],
    ..oracle::GOVERN_THE_GUILDLESS
};
