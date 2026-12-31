use cantrip_api::*;
use cantrip_mechanics::{damage_target, targets};
use cantrip_oracle as oracle;

/// "Bosh deals damage equal to the sacrificed artifact's mana value to any target" (CR 701.21, 608.2h, 202.3): the mana value the
/// artifact this cost sacrificed (`Query::cost_objects`) had as it last existed on the battlefield; a zero mana value deals none.
fn damage_equal_to_sacrificed_artifacts_mana_value(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let amount = g.cost_objects(item).first().map_or(0, |&artifact| g.mana_value(artifact));
    damage_target(g, item, 0, amount);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}{R}").and(sacrifice(1, targets::filters::artifact)),
        damage_equal_to_sacrificed_artifacts_mana_value,
        "{3}{R}, Sacrifice an artifact: Bosh deals damage equal to the sacrificed artifact's mana value to any target.",
    )
    .targets(&[targets::ANY])],
    ..oracle::BOSH_IRON_GOLEM
};
