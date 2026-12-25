use cantrip_api::*;
use cantrip_mechanics::{choose_one_or_more_colors, effects, forecast, targets};
use cantrip_oracle as oracle;

/// "Target monocolored creature" (CR 105.2a, 115.1): a creature that is exactly one color, whoever controls it; a colorless or a
/// multicolored one is not.
fn monocolored_creature(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_filter(q, asker, t) && matches!(t, Target::Object(id) if q.chars(id).colors.is_monocolored())
}

/// "Target creature becomes the color or colors of your choice until end of turn" (CR 105.3, 613.1e): chosen as the ability
/// resolves (CR 608.2d), and the new colors replace all it had. With the target illegal nothing is chosen (CR 608.2b).
fn target_creature_becomes_chosen_colors(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let colors = choose_one_or_more_colors(g, item.controller, item.object, item.ability.card)?;
    g.add_effect(item.object, creature, EffectKind::SetColors(colors), Duration::EndOfTurn);
    Ok(())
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
