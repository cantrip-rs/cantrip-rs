use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Create a number of Food tokens equal to the number of nontoken creatures you had enter the battlefield under your control
/// this turn." (CR 603.6a, 111.10b): judged as each entered, whatever has happened to it since (ruling 2021-04-16).
fn food_for_each_creature_that_entered(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let count = g.history().entered().filter(|e| e.controller == you && e.is(CardType::Creature) && !g.obj(e.permanent).token).count();
    tokens::create(g, you, &tokens::FOOD, count as u32)?;
    Ok(())
}

/// "Target creature gains indestructible until end of turn. Tap it." (CR 702.12b, 701.26a).
fn indestructible_then_tap(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    effects::target_creature_gains_indestructible(g, item)?;
    g.end_sentence();
    g.tap(creature);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_END_STEP,
            food_for_each_creature_that_entered,
            "At the beginning of your end step, create a number of Food tokens equal to the number of nontoken creatures you had enter the battlefield under your control this turn.",
        ),
        ability(
            cost("{1}").and(sacrifice(1, targets::filters::food)),
            indestructible_then_tap,
            "{1}, Sacrifice a Food: Target creature gains indestructible until end of turn. Tap it.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::GYOME_MASTER_CHEF
};

pub static EXTRA: &[&CardDef] = &[&tokens::FOOD];
