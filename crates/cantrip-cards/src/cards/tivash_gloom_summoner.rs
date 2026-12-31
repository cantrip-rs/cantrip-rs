use cantrip_api::*;
use cantrip_mechanics::history::you_gained_life_this_turn;
use cantrip_mechanics::triggers::YOUR_END_STEP;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

const PAY_X_LIFE: Question = Question::new(
    "PayLife",
    "pay {cost} to create a black Demon creature token with flying, as big as the life you gained this turn?",
    "",
    "Pay {cost}",
    "Don't pay",
);

/// "You may pay X life, where X is the amount of life you gained this turn. If you do, create an X/X black Demon creature token with
/// flying" (CR 603.2, 118.12a, 111.4, 608.2d): X is the life gained as the ability resolves, the payment is asked then, and the
/// token is sized as it is made (`create_sized`), so it is never a 0/0 or a 5/5 for a moment.
fn pay_x_life_for_a_demon(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = g.history().life_gained(item.controller);
    if g.may_pay(g.item_asker(item, item.controller), item.object, Cost::pay_life(x), &PAY_X_LIFE)? {
        tokens::create_sized(g, item.object, item.controller, &tokens::DEMON, (x as i32, x as i32), 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOUR_END_STEP,
        pay_x_life_for_a_demon,
        "At the beginning of your end step, if you gained life this turn, you may pay X life, where X is the amount of life you gained this turn. If you do, create an X/X black Demon creature token with flying.",
    )
    .condition(you_gained_life_this_turn)],
    ..oracle::TIVASH_GLOOM_SUMMONER
};

pub static EXTRA: &[&CardDef] = &[&tokens::DEMON];
