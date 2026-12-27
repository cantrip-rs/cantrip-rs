use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, fight, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "This creature fights another target creature you control. When this creature dies this turn, return it to the battlefield
/// transformed under your control." (CR 701.14a, 603.7b): the second sentence is set up as the ability resolves, so it returns
/// whatever it dies of that turn, this fight included.
fn fight_then_watch_for_its_death(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    fight::this_fights_first_target(g, item)?;
    g.end_sentence();
    delayed::this_turn(g, item, item.object);
    Ok(())
}

static GOLEM: CardDef = CardDef {
    types: TypeSet::of(&[CardType::Artifact, CardType::Creature]),
    power: Some(4),
    toughness: Some(4),
    ..token!(Golem)
};

/// "{4}, {T}: Create a 4/4 colorless Golem artifact creature token." (CR 111.3).
fn make_a_golem(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &GOLEM, 1)?;
    Ok(())
}

pub static BACK: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_any_color(2), "{T}: Add two mana of any one color."),
        ability(cost("{4}, {T}"), make_a_golem, "{4}, {T}: Create a 4/4 colorless Golem artifact creature token."),
    ],
    ..oracle::GOLD_FORGE_GARRISON
};

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}"),
        fight_then_watch_for_its_death,
        "{2}: This creature fights another target creature you control. When this creature dies this turn, return it to the battlefield transformed under your control.",
    )
    .targets(&[targets::OTHER_CREATURE_YOU_CONTROL])],
    delayed: &[triggered(
        triggers::THIS_DIES,
        effects::return_it_transformed_under_your_control,
        "When this creature dies this turn, return it to the battlefield transformed under your control.",
    )],
    back: Some(&BACK),
    ..oracle::GOLDEN_GUARDIAN
};

pub static EXTRA: &[&CardDef] = &[&GOLEM];
