use cantrip_api::*;
use cantrip_mechanics::{attach::equip, copy, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::AN_ABILITY_OF_EQUIPPED_CREATURE_IS_ACTIVATED,
            copy::copy_the_activated_ability,
            "Whenever an ability of equipped creature is activated, if it isn't a mana ability, copy that ability. You may choose new targets for the copy.",
        ),
        equip(mana("{3}"), "Equip {3}"),
    ],
    ..oracle::ILLUSIONISTS_BRACERS
};
