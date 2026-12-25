use cantrip_api::*;
use cantrip_mechanics::{effects, pump, total_toughness_of_creatures_you_control, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "BecomeTotalToughness",
    "have your life total become the total toughness of creatures you control?",
    "Counted as the ability resolves",
    "Change your life total",
    "Keep your life total",
);

/// "You may have your life total become the total toughness of creatures you control" (CR 119.5, 608.2d): the choice is made and
/// the toughness added up as the ability resolves; you gain or lose the difference.
fn may_have_your_life_total_become_total_toughness(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        let total = total_toughness_of_creatures_you_control(g, item.controller);
        g.set_life_total(item.controller, total.clamp(i32::MIN.into(), i32::MAX.into()) as i32);
    }
    Ok(())
}

/// "This creature gets +X/+X until end of turn, where X is your life total" (CR 608.2h): X is read as the ability resolves,
/// and is 0 where the life total is below 0 (CR 107.1b).
fn grow(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = g.state().player(item.controller).life.max(0);
    instruction(g, |g| {
        pump(g, item.object, item.object, x, x);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            may_have_your_life_total_become_total_toughness,
            "When this creature enters, you may have your life total become the total toughness of creatures you control.",
        ),
        ability(
            cost("{5}{W}"),
            grow,
            "{5}{W}: This creature gets +X/+X until end of turn, where X is your life total.",
        ),
    ],
    ..oracle::LOXODON_LIFECHANTER
};
