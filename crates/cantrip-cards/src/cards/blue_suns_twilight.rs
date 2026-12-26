use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Target creature with mana value X or less" (CR 107.3a, 202.3): X is announced before the target is chosen (`late_targets`).
fn creature_with_mana_value_x_or_less(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_filter(q, asker, t) && t.object().is_some_and(|id| targets::mana_value_is_x_or_less(q, id))
}

/// "Gain control of target creature with mana value X or less. If X is 5 or more, create a token that's a copy of that creature."
/// (CR 611.2a, 613.1b, 707.2, 111.1).
fn twilight(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.gain_control(item.object, creature, item.controller, Duration::Indefinite);
    g.end_sentence();
    if item.x >= 5 {
        g.create_token_copies(creature, item.controller, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(creature_with_mana_value_x_or_less)], twilight),
    late_targets: true,
    ..oracle::BLUE_SUNS_TWILIGHT
};
