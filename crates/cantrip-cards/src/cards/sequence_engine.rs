use cantrip_api::*;
use cantrip_mechanics::{targets, tokens};
use cantrip_oracle as oracle;

/// "Target creature card with mana value X from a graveyard" (CR 115.1, 202.3, 107.3a): a creature card in any graveyard, judged
/// against the X announced for the cost (`targets::mana_value_is_x`), and again as the ability resolves (CR 608.2b).
fn creature_card_in_a_graveyard_with_mana_value_x(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if (targets::CREATURE_CARD_IN_A_GRAVEYARD.filter)(q, asker, t) && targets::mana_value_is_x(q, id))
}

const CREATURE_CARD_WITH_MANA_VALUE_X: TargetSpec = target(creature_card_in_a_graveyard_with_mana_value_x);

/// "Exile target creature card with mana value X from a graveyard. Create a 0/0 green and blue Fractal creature token. Put X +1/+1
/// counters on it." (CR 701.13a, 111.1, 122.1): with the target gone the ability does nothing, not even the token (CR 608.2b); the
/// counters are put on after the token is made, so with X of 0 it dies as a state-based action (CR 704.5f).
fn exile_then_make_a_fractal(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    g.exile(card);
    g.end_sentence();
    tokens::create_with_counters(g, item.controller, &tokens::FRACTAL, item.x as i32)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{X}").and(TAP), exile_then_make_a_fractal, "{X}, {T}: Exile target creature card with mana value X from a graveyard. Create a 0/0 green and blue Fractal creature token. Put X +1/+1 counters on it. Activate only as a sorcery.")
        .targets(&[CREATURE_CARD_WITH_MANA_VALUE_X])
        .targets_after_x()
        .sorcery_speed()],
    ..oracle::SEQUENCE_ENGINE
};

pub static EXTRA: &[&CardDef] = &[&tokens::FRACTAL];
