use cantrip_api::*;
use cantrip_mechanics::{damage_target, effects, monarch, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Target player becomes the monarch. Denethor deals 3 damage to any target." Each target is checked on its own (CR 608.2b), and
/// the damage comes from Denethor even though it was sacrificed to pay for the ability (CR 608.2h).
fn target_player_becomes_the_monarch_then_3_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    monarch::target_player_becomes_the_monarch(g, item)?;
    damage_target(g, item, 1, 3);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::scry_two, "When Denethor enters, scry 2."),
        ability(
            cost("{3}{R}").and(TAP).and(SACRIFICE_THIS),
            target_player_becomes_the_monarch_then_3_damage,
            "{3}{R}, {T}, Sacrifice Denethor: Target player becomes the monarch. Denethor deals 3 damage to any target.",
        )
        .targets(&[targets::PLAYER, targets::ANY]),
    ],
    ..oracle::DENETHOR_STONE_SEER
};
