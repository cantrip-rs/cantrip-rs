use cantrip_api::*;
use cantrip_mechanics::attach::{attach_this_to_the_token, equip};
use cantrip_mechanics::triggers::{EQUIPPED_CREATURE_ATTACKS_SUBJECT, THIS_ENTERS};
use cantrip_mechanics::{double, targets, tokens};
use cantrip_oracle as oracle;

/// "Create a 0/0 green and blue Fractal creature token. Put X +1/+1 counters on it and attach this Equipment to it." (CR 107.3m,
/// 111.1, 122.1, 701.3a): X is the X this was cast with (0 entering some other way), and the counters are put on after the token
/// is made, so a 0/0 with none dies as a state-based action (CR 704.5f).
fn fractal_with_x_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = g.obj(item.object).x as i32;
    let made = tokens::create_with_counters(g, item.controller, &tokens::FRACTAL, x)?;
    attach_this_to_the_token(g, item, &made)
}

/// "Double the number of +1/+1 counters on it." (CR 701.10e): the equipped creature, if it is still on the battlefield.
fn double_its_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(creature) = item.subject
        && targets::permanent(g, creature)
    {
        double::counters(g, &[creature], CounterKind::PlusOne);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            fractal_with_x_counters,
            "When this Equipment enters, create a 0/0 green and blue Fractal creature token. Put X +1/+1 counters on it and attach this Equipment to it.",
        ),
        triggered(
            EQUIPPED_CREATURE_ATTACKS_SUBJECT,
            double_its_counters,
            "Whenever equipped creature attacks, double the number of +1/+1 counters on it.",
        ),
        equip(mana("{2}"), "Equip {2}"),
    ],
    ..oracle::FRACTAL_HARNESS
};

pub static EXTRA: &[&CardDef] = &[&tokens::FRACTAL];
