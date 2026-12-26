use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::regenerate;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            effects::sacrifice_this_unless_you_discard_a_card,
            "At the beginning of your upkeep, sacrifice this creature unless you discard a card.",
        ),
        ability(cost("{2}"), effects::damage_first_target::<1>, "{2}: This creature deals 1 damage to target creature.")
            .targets(&[targets::CREATURE]),
        ability(cost("{2}"), regenerate::this_effect, "{2}: Regenerate this creature."),
    ],
    ..oracle::MASTICORE
};
