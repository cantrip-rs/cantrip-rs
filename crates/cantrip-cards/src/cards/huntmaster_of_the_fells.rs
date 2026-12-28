use cantrip_api::*;
use cantrip_mechanics::{damage_each_target, targets, tokens, triggers, werewolves};
use cantrip_oracle as oracle;

/// "Create a 2/2 green Wolf creature token and you gain 2 life." (CR 111.1, 119.3): both happen whatever became of the creature.
fn a_wolf_and_2_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_a_wolf(g, item)?;
    g.gain_life(item.controller, 2);
    Ok(())
}

/// "It deals 2 damage to target opponent or planeswalker and 2 damage to up to one target creature that player or that
/// planeswalker's controller controls." (CR 120.3, 608.2b): dealt at once to each target still legal.
fn two_damage_to_each_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_each_target(g, item, 2);
    Ok(())
}

pub static BACK: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_TRANSFORMS,
            two_damage_to_each_target,
            "Whenever this creature transforms into Ravager of the Fells, it deals 2 damage to target opponent or planeswalker and 2 damage to up to one target creature that player or that planeswalker's controller controls.",
        )
        .targets(&[targets::OPPONENT_OR_PLANESWALKER, up_to_one(targets::creature_controlled_by_first_target_or_its_controller)]),
        werewolves::TRANSFORM_AFTER_TWO_SPELLS,
    ],
    ..oracle::RAVAGER_OF_THE_FELLS
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS_OR_TRANSFORMS,
            a_wolf_and_2_life,
            "Whenever this creature enters or transforms into Huntmaster of the Fells, create a 2/2 green Wolf creature token and you gain 2 life.",
        ),
        werewolves::TRANSFORM_AFTER_NO_SPELLS,
    ],
    back: Some(&BACK),
    ..oracle::HUNTMASTER_OF_THE_FELLS
};

pub static EXTRA: &[&CardDef] = &[&tokens::WOLF];
