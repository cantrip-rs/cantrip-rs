use cantrip_api::*;
use cantrip_mechanics::{damage_target, effects, exile_and_return_transformed, extort, history, lands, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Exile Sorin, then return him to the battlefield transformed under his owner's control." (CR 712.11a): nothing if he has left
/// the battlefield since the trigger (CR 400.7).
fn transform_into_the_back(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let owner = g.obj(item.object).owner;
    exile_and_return_transformed(g, item.object, owner)
}

/// "\u{2212}1: Sorin deals damage equal to the amount of life you gained this turn to any target." The amount is read as the
/// ability resolves (CR 608.2h), with nothing taken off for life lost in the turn (the rulings).
fn minus_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let amount = g.history().life_gained(item.controller);
    damage_target(g, item, 0, amount);
    Ok(())
}

/// "\u{2212}6: Gain control of target creature. It becomes a Vampire in addition to its other types. Put a lifelink counter on it if
/// you control a white permanent other than that creature or Sorin." What you control is looked at after the first two sentences
/// (CR 608.2c). "White" is read through the words of his text (CR 612.2).
fn minus_six(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = effects::gain_control_of_target_and_add_type::<{ lands::sub(Subtype::Vampire) }>(g, item) else { return Ok(()) };
    let white = g.words(item.object).color(Color::White);
    let another_white_permanent = g
        .state()
        .battlefield()
        .iter()
        .any(|&id| id != creature && id != item.object && g.controller(id) == item.controller && g.chars(id).colors.has(white));
    if another_white_permanent {
        g.add_counters(creature, CounterKind::Lifelink, 1);
    }
    Ok(())
}

pub static BACK: CardDef = CardDef {
    abilities: &[
        extort::EXTORT,
        ability(loyalty(2), tokens::create_a_food_token, "+2: Create a Food token."),
        ability(loyalty(-1), minus_one, "\u{2212}1: Sorin deals damage equal to the amount of life you gained this turn to any target.")
            .targets(&[targets::ANY]),
        ability(
            loyalty(-6),
            minus_six,
            "\u{2212}6: Gain control of target creature. It becomes a Vampire in addition to its other types. Put a lifelink counter on it if you control a white permanent other than that creature or Sorin.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::SORIN_RAVENOUS_NEONATE
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        extort::EXTORT,
        // Every main phase of the turn but the first is a postcombat main phase (CR 505.1a), and each of them sets this off.
        triggered(
            triggers::EACH_OF_YOUR_POSTCOMBAT_MAIN_PHASES,
            transform_into_the_back,
            "At the beginning of each of your postcombat main phases, if you gained 3 or more life this turn, exile Sorin, then return him to the battlefield transformed under his owner's control.",
        )
        .condition(history::you_gained_three_or_more_life_this_turn),
    ],
    back: Some(&BACK),
    ..oracle::SORIN_OF_HOUSE_MARKOV
};
