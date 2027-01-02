use cantrip_api::*;
use cantrip_mechanics::{destroy_target, targets, tokens};
use cantrip_oracle as oracle;

/// "Destroy target creature. If that creature had a +1/+1 counter on it, create a 1/1 green Snake creature token." (CR 608.2h):
/// the counter is read from the creature as it last was on the battlefield (CR 400.7), before it is destroyed. Nothing happens
/// when the target is gone (CR 608.2b).
fn destroy_and_maybe_snake(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let had_plus_one = g.obj(creature).counters(CounterKind::PlusOne) > 0;
    destroy_target(g, item, 0);
    if had_plus_one {
        g.end_sentence();
        tokens::create(g, item.controller, &tokens::SNAKE_1_1, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], destroy_and_maybe_snake),
    ..oracle::RITE_OF_THE_SERPENT
};
