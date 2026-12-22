use cantrip_api::*;
use cantrip_mechanics::{discover, effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            discover::discover_n::<5>,
            "When this creature enters, discover 5.",
        ),
        ability(
                cost("{2}{R}").and(DISCARD_THIS),
                effects::damage_first_target::<3>,
                "{2}{R}, Discard this card: It deals 3 damage to target creature or planeswalker.",
            )
            .targets(&[targets::CREATURE_OR_PLANESWALKER])
            .from(ZoneKind::Hand),
    ],
    ..oracle::TRUMPETING_CARNOSAUR
};
