use cantrip_api::*;
use cantrip_mechanics::{choose, effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Target creature an opponent controls with power 3 or greater" (CR 115.1): judged as it is chosen and again as the ability
/// resolves (CR 608.2b), with the power the layers give now. Only Ajani Fells the Godsire prints it, so the filter stays here.
fn creature_an_opponent_controls_with_power_three_or_greater(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::CREATURE_AN_OPPONENT_CONTROLS.filter)(q, asker, t)
        && matches!(t, Target::Object(id) if q.chars(id).power.is_some_and(|power| power >= 3))
}

const CREATURE_AN_OPPONENT_CONTROLS_WITH_POWER_3_OR_GREATER: TargetSpec = target(creature_an_opponent_controls_with_power_three_or_greater);

/// II: "Create a 2/1 white Cat Warrior creature token, then put a vigilance counter on a creature you control." (CR 111.1, 122.1a,
/// 608.2d): the token is made first, so it can be the creature that gets the counter. The creature is not a target: the controller
/// chooses it as the chapter resolves, from the creatures they control then. The Cat is always one of them.
fn create_cat_then_vigilance_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::CAT_WARRIOR, 1)?;
    let creatures: Vec<Target> = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| g.chars(id).is(CardType::Creature))
        .map(Target::Object)
        .collect();
    if let Some(Target::Object(creature)) = choose::one_target(g, item.controller, item.object, creatures, "Choose a creature you control to put a vigilance counter on")? {
        g.add_counters(creature, CounterKind::Vigilance, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, effects::exile_first_target, "I \u{2014} Exile target creature an opponent controls with power 3 or greater.")
            .targets(&[CREATURE_AN_OPPONENT_CONTROLS_WITH_POWER_3_OR_GREATER]),
        chapter(2, create_cat_then_vigilance_counter, "II \u{2014} Create a 2/1 white Cat Warrior creature token, then put a vigilance counter on a creature you control."),
        chapter(3, effects::target_gains_double_strike, "III \u{2014} Target creature you control gains double strike until end of turn.")
            .targets(&[targets::CREATURE_YOU_CONTROL]),
    ],
    ..oracle::AJANI_FELLS_THE_GODSIRE
};

pub static EXTRA: &[&CardDef] = &[&tokens::CAT_WARRIOR];
