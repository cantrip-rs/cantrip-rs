use cantrip_api::*;
use cantrip_mechanics::{damage_each_target, effects, targets, triggers};
use cantrip_oracle as oracle;

fn one_damage_to_each(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_each_target(g, item, 1);
    Ok(())
}

pub static BACK: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        effects::damage_first_target::<2>,
        "Whenever this creature attacks, it deals 2 damage to any target.",
    )
    .targets(&[targets::ANY])],
    ..oracle::ERUPTING_DREADWOLF
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, one_damage_to_each, "When this creature enters, it deals 1 damage to each of up to two target creatures.")
            .targets(&[targets::CREATURE.between(0, 2)]),
        ability(cost("{4}{R}{R}"), effects::transform_self, "{4}{R}{R}: Transform this creature."),
    ],
    back: Some(&BACK),
    ..oracle::SMOLDERING_WEREWOLF
};
