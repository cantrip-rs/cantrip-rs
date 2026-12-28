use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{choose, echo, targets};
use cantrip_oracle as oracle;

/// The most its controller may choose. The card names no limit (CR 107.1); this one is past any life total or toughness play
/// reaches, and small enough that the damage, doubled four times over, is counted exactly (KI-197, beyond practical scale).
const MOST: u32 = 100_000_000;

/// "Echo {X}, where X is your life total": the total as the echo ability resolves (the ruling), and 0 of a negative one (CR
/// 107.1b).
fn pay_your_life_total(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let life = g.state().player(item.controller).life.max(0) as u32;
    echo::resolve(g, item, Cost::mana(ManaCost { generic: life, ..ManaCost::ZERO }), &echo::PAY)
}

/// "It deals an amount of damage of your choice to you and target creature. The damage can't be prevented." (CR 120.3, 615.12):
/// the number is chosen as the ability resolves (the ruling), 0 included, and each is dealt that much at once.
fn damage_of_your_choice(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let you = item.controller;
    let amount = choose::number(g, you, item.object, 0, MOST, "Choose how much damage")?;
    g.damage_together_unpreventable(&[(item.object, Target::Player(you), amount), (item.object, Target::Object(creature), amount)]);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        echo::ability(pay_your_life_total, "This creature has echo {X}, where X is your life total."),
        triggered(
            THIS_ENTERS,
            damage_of_your_choice,
            "When this creature enters, it deals an amount of damage of your choice to you and target creature. The damage can't be prevented.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::VOLCANO_HELLION
};
