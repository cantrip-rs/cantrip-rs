use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::regenerate;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, sacrifice this creature unless you pay {G}{G}." (CR 118.12a, 701.21a).
fn sacrifice_creature_unless_pay_gg(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::sacrifice_this_unless_pay(g, item, cost("{G}{G}"))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            sacrifice_creature_unless_pay_gg,
            "At the beginning of your upkeep, sacrifice this creature unless you pay {G}{G}.",
        ),
        ability(cost("{1}{G}"), regenerate::this_effect, "{1}{G}: Regenerate this creature."),
    ],
    ..oracle::CHILD_OF_GAEA
};
