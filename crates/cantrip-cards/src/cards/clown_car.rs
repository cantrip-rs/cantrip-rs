use cantrip_api::*;
use cantrip_mechanics::{crew::crew, tokens, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Roll X six-sided dice. For each odd result, create a 1/1 white Clown Robot artifact creature token. For each even result, put a +1/+1
/// counter on this Vehicle." (CR 706.1, 706.2, 608.2c): one roll of X dice, X the value chosen as it was cast (CR 107.3m), each die's
/// result read after every modifier, so it may be below 1 or above 6. A Vehicle that has left is a new object and gets no counter (CR
/// 400.7).
fn roll_the_car(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rolls = g.roll_dice(item.controller, 6, u32::from(g.obj(item.object).x));
    let odd = rolls.iter().filter(|roll| roll.result % 2 != 0).count();
    let even = rolls.len() - odd;
    tokens::create(g, item.controller, &tokens::CLOWN_ROBOT, odd as u32)?;
    if even > 0 && g.is_on_battlefield(item.object) {
        g.add_counters(item.object, CounterKind::PlusOne, even as i32);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            roll_the_car,
            "When this Vehicle enters, roll X six-sided dice. For each odd result, create a 1/1 white Clown Robot artifact creature token. For each even result, put a +1/+1 counter on this Vehicle.",
        ),
        crew(2, "Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes an artifact creature until end of turn.)"),
    ],
    ..oracle::CLOWN_CAR
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLOWN_ROBOT];
