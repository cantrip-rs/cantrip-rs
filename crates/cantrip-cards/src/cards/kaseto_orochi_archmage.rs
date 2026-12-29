use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature can't be blocked this turn. If that creature is a Snake, it gets +2/+2 until end of turn." (CR 608.2c,
/// 608.2h, 612.1, 611.2a): whether it is a Snake is asked as the ability resolves, the word read through this ability's words.
fn cant_be_blocked_and_a_snake_gets_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    effects::target_creature_cant_be_blocked_this_turn(g, item)?;
    g.end_sentence();
    let snake = g.words(item.object).subtype(Subtype::Snake);
    if g.chars(creature).has_subtype(snake) {
        g.add_effect(item.object, creature, EffectKind::Pump(2, 2), Duration::EndOfTurn);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{G}{U}"),
        cant_be_blocked_and_a_snake_gets_two,
        "{G}{U}: Target creature can't be blocked this turn. If that creature is a Snake, it gets +2/+2 until end of turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::KASETO_OROCHI_ARCHMAGE
};
