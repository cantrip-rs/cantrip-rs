use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::regenerate;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, sacrifice this creature unless you discard a card." (CR 118.12a, 701.21a).
fn sacrifice_creature_unless_discard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::sacrifice_this_unless_pay(g, item, discard_cards(1))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            sacrifice_creature_unless_discard,
            "At the beginning of your upkeep, sacrifice this creature unless you discard a card.",
        ),
        ability(cost("{2}"), effects::damage_first_target::<1>, "{2}: This creature deals 1 damage to target creature.")
            .targets(&[targets::CREATURE]),
        ability(cost("{2}"), regenerate::this_effect, "{2}: Regenerate this creature."),
    ],
    ..oracle::MASTICORE
};
