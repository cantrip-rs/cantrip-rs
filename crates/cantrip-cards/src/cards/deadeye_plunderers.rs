use cantrip_api::*;
use cantrip_mechanics::statics::{itself, plus_per_artifact_you_control};
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "This creature gets +1/+1 for each artifact you control." (CR 613.4c): the same count as Nim Lasher's +1/+0.
    statics: &[static_ability(Layer::PtModify, itself, plus_per_artifact_you_control::<1, 1>, "This creature gets +1/+1 for each artifact you control.")],
    // "{2}{U}{B}: Create a Treasure token." The Treasure is a token, not a mana ability (CR 605.1a).
    abilities: &[ability(
        cost("{2}{U}{B}"),
        tokens::create_a_treasure,
        "{2}{U}{B}: Create a Treasure token. (It's an artifact with \"{T}, Sacrifice this token: Add one mana of any color.\")",
    )],
    ..oracle::DEADEYE_PLUNDERERS
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
