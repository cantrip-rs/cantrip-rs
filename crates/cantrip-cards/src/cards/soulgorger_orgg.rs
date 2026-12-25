use cantrip_api::*;
use cantrip_mechanics::triggers::{THIS_ENTERS, THIS_LEAVES};
use cantrip_oracle as oracle;

/// "You lose all but 1 life" (CR 119.3): the life above 1, none with 1 or less. The life actually lost, after any replacement, is
/// kept with this creature and the player for the linked ability (CR 607.1), added to what the ability took before if it triggered
/// more than once.
fn lose_all_but_1_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let by = g.linked(item);
    let before = g.state().chosen_number(by).unwrap_or(0);
    let over_one = g.state().player(you).life.saturating_sub(1);
    let lost = g.lose_life_together(&[(you, over_one)]);
    g.remember_chosen_player(by, you);
    g.remember_chosen(by, ChosenValue::Number(before.saturating_add(lost as u32)));
    Ok(())
}

/// "You gain life equal to the life you lost when it entered" (CR 119.3, 607.1): nothing if the enters ability hasn't resolved, and
/// nothing for a player who took control of this creature later, who lost no life to it.
fn gain_the_life_you_lost(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let by = g.linked(item);
    if let (Some(player), Some(lost)) = (g.state().chosen_player(by), g.state().chosen_number(by))
        && player == item.controller
    {
        g.gain_life(player, lost as i32);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, lose_all_but_1_life, "When this creature enters, you lose all but 1 life."),
        triggered(
            THIS_LEAVES,
            gain_the_life_you_lost,
            "When this creature leaves the battlefield, you gain life equal to the life you lost when it entered.",
        ),
    ],
    ..oracle::SOULGORGER_ORGG
};
