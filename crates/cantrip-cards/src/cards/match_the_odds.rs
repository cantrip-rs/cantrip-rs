use cantrip_api::*;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// "Create a 1/1 white Ally creature token. Put a +1/+1 counter on it for each creature your opponents control." The instructions
/// are followed in order (CR 608.2c), so the creatures are counted once the token is there: one that Crafty Cutpurse's effect put
/// under an opponent's control is itself a creature your opponents control. The counters are put on the token made (CR 111.1,
/// 122.1), or on each of them if an effect makes more than one.
fn ally_with_a_counter_for_each_opposing_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let made = tokens::create(g, you, &tokens::ALLY, 1)?;
    g.end_sentence();
    let theirs = effects::creatures_on_the_battlefield(g).into_iter().filter(|&id| g.controller(id) != you).count();
    effects::counters_on_each(g, &made, CounterKind::PlusOne, theirs as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], ally_with_a_counter_for_each_opposing_creature), ..oracle::MATCH_THE_ODDS };

pub static EXTRA: &[&CardDef] = &[&tokens::ALLY];
