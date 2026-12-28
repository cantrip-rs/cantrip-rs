use cantrip_api::*;
use cantrip_mechanics::{targets, tokens};
use cantrip_oracle as oracle;

/// "Choose target creature. Roll X six-sided dice. For each even result, put two -1/-1 counters on that creature. For each odd result,
/// create a 1/2 blue Bird creature token with flying named Storm Crow." (CR 706.1, 706.2, 608.2c): one roll of X dice, each result
/// read after every modifier, so it may be below 1 or above 6 (the ruling of 2022-10-07). With the creature gone the spell doesn't
/// resolve and nothing is rolled (CR 608.2b).
fn murder_attempted(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let rolls = g.roll_dice(item.controller, 6, item.x);
    let odd = rolls.iter().filter(|roll| roll.result % 2 != 0).count();
    let even = rolls.len() - odd;
    if even > 0 {
        g.add_counters(creature, CounterKind::MinusOne, 2 * even as i32);
    }
    tokens::create(g, item.controller, &tokens::STORM_CROW, odd as u32)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], murder_attempted), ..oracle::ATTEMPTED_MURDER };

pub static EXTRA: &[&CardDef] = &[&tokens::STORM_CROW];
