use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::tokens;
use cantrip_mechanics::triggers::{CREATURE_YOU_CONTROL_DIES, THIS_ENTERS};
use cantrip_oracle as oracle;

/// The second ability, "Whenever a creature you control dies, each opponent loses 1 life and you gain 1 life", triggers once
/// for each creature, including those dying as the Bastion leaves the battlefield with them (CR 603.10a).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, tokens::create_human_soldiers::<1>, "When this enchantment enters, create a 1/1 white Human Soldier creature token."),
        triggered(
            CREATURE_YOU_CONTROL_DIES,
            effects::each_opponent_loses_1_life_you_gain_1,
            "Whenever a creature you control dies, each opponent loses 1 life and you gain 1 life.",
        ),
    ],
    ..oracle::BASTION_OF_REMEMBRANCE
};

pub static EXTRA: &[&CardDef] = &[&tokens::HUMAN_SOLDIER];
