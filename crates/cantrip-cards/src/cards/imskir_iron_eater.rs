use cantrip_api::*;
use cantrip_mechanics::{affinity, artifacts_you_control, damage_target, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "You draw X cards and you lose X life, where X is half the number of artifacts you control, rounded down." (CR 608.2h,
/// 107.1a): X is counted once, as the ability resolves (the ruling).
fn draw_and_lose(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = artifacts_you_control(g, item.controller) as u32 / 2;
    effects::draw(g, item, x)?;
    g.lose_life(item.controller, x as i32);
    Ok(())
}

/// "Imskir deals damage equal to the sacrificed artifact's mana value to any target." (CR 701.21a, 608.2h, 202.3): the mana value
/// the artifact the cost sacrificed had as it last existed (the ruling; an {X} on the battlefield counts as 0, CR 202.3e).
fn damage_equal_to_sacrificed_mana_value(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let amount = g.cost_objects(item).first().map_or(0, |&artifact| g.mana_value(artifact));
    damage_target(g, item, 0, amount);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[affinity::for_artifacts],
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            draw_and_lose,
            "When Imskir enters, you draw X cards and you lose X life, where X is half the number of artifacts you control, rounded down.",
        ),
        ability(
            cost("{3}{R}").and(sacrifice(1, targets::filters::artifact)),
            damage_equal_to_sacrificed_mana_value,
            "{3}{R}, Sacrifice an artifact: Imskir deals damage equal to the sacrificed artifact's mana value to any target.",
        )
        .targets(&[targets::ANY]),
    ],
    ..oracle::IMSKIR_IRON_EATER
};
