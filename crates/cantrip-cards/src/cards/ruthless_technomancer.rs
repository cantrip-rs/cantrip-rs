use cantrip_api::*;
use cantrip_mechanics::{effects, history, select, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "You may sacrifice another creature you control. If you do, create a number of Treasure tokens equal to that creature's power" (CR
/// 608.2c, 701.21a, 111.10a): the power it last had on the battlefield (CR 608.2h), and none for a power below zero (CR 107.1b).
fn may_sacrifice_another_creature_for_treasures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = select::another_creature_permanents(select::up_to(1));
    let sacrificed = effects::may_sacrifice(g, item.controller, item.object, rule)?;
    let Some(&card) = sacrificed.objects().first() else { return Ok(()) };
    g.end_sentence();
    let power = history::power_of_sacrificed_permanent(g, card).max(0) as u32;
    tokens::create_by_rule(g, item.controller, &tokens::TREASURE, power, false)?;
    Ok(())
}

/// "Target creature card with power X or less from your graveyard" (CR 107.3a, 115.1): judged against the X announced, so the slot is
/// chosen after X, and again as the ability resolves (CR 608.2b).
fn creature_card_in_your_graveyard_with_power_x_or_less(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard(q, asker, t, &[CardType::Creature])
        && matches!(t, Target::Object(id) if q.announced_x().is_none_or(|x| q.chars(id).power.is_some_and(|power| i64::from(power) <= i64::from(x))))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            may_sacrifice_another_creature_for_treasures,
            "When this creature enters, you may sacrifice another creature you control. If you do, create a number of Treasure tokens equal to that creature's power.",
        ),
        // X is the number of artifacts sacrificed as the cost (CR 107.3a, 118.8).
        ability(
            cost("{2}{B}").and(measured(&pay::chosen::SACRIFICE, targets::filters::artifact)),
            effects::return_first_target_to_battlefield,
            "{2}{B}, Sacrifice X artifacts: Return target creature card with power X or less from your graveyard to the battlefield. X can't be 0.",
        )
        .targets(&[target(creature_card_in_your_graveyard_with_power_x_or_less)])
        .targets_after_x()
        .x_cant_be_zero(),
    ],
    ..oracle::RUTHLESS_TECHNOMANCER
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
