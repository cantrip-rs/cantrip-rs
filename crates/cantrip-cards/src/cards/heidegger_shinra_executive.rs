use cantrip_api::*;
use cantrip_mechanics::{permanents_with_subtype_you_control, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Target creature you control gets +X/+0 until end of turn, where X is the number of Soldiers you control": counted once,
/// as this resolves (the ruling, CR 608.2h).
fn target_gets_power_for_your_soldiers(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let soldier = g.words(item.object).subtype(Subtype::Soldier);
    let x = permanents_with_subtype_you_control(g, item.controller, soldier) as i32;
    cantrip_mechanics::pump(g, item.object, creature, x, 0);
    Ok(())
}

/// "Create a number of 1/1 white Soldier creature tokens equal to the number of opponents who control more creatures than
/// you": each opponent compared as this resolves (CR 608.2h); equal is not more.
fn a_soldier_for_each_opponent_with_more_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let mine = cantrip_mechanics::creatures_you_control(g, you);
    let count = g.state().opponents(you).filter(|&p| cantrip_mechanics::creatures_you_control(g, p) > mine).count() as u32;
    tokens::create(g, you, &tokens::SOLDIER, count)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::BEGINNING_OF_YOUR_COMBAT,
            target_gets_power_for_your_soldiers,
            "At the beginning of combat on your turn, target creature you control gets +X/+0 until end of turn, where X is the number of Soldiers you control.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL]),
        triggered(
            triggers::YOUR_END_STEP,
            a_soldier_for_each_opponent_with_more_creatures,
            "At the beginning of your end step, create a number of 1/1 white Soldier creature tokens equal to the number of opponents who control more creatures than you.",
        ),
    ],
    ..oracle::HEIDEGGER_SHINRA_EXECUTIVE
};

pub static EXTRA: &[&CardDef] = &[&tokens::SOLDIER];
