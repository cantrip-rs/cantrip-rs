use cantrip_api::*;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// "Create a 1/1 white Ally creature token. Put a +1/+1 counter on it for each creature your opponents control." The creatures
/// are counted as this resolves (CR 608.2c), before the token is put onto the battlefield under the caster's control, so the
/// token itself is never among them. The counters are put on the token made (CR 111.1, 122.1), or on each of them if an effect
/// makes more than one.
fn ally_with_a_counter_for_each_opposing_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let theirs = effects::creatures_on_the_battlefield(g).into_iter().filter(|&id| g.controller(id) != you).count();
    tokens::create_with_counters(g, you, &tokens::ALLY, theirs as i32)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], ally_with_a_counter_for_each_opposing_creature), ..oracle::MATCH_THE_ODDS };

pub static EXTRA: &[&CardDef] = &[&tokens::ALLY];
