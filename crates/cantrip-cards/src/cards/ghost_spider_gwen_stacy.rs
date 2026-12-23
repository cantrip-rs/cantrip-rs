use cantrip_api::*;
use cantrip_mechanics::attacking_creatures;
use cantrip_mechanics::triggers::THIS_ATTACKS;
use cantrip_oracle as oracle;

/// "Whenever Ghost-Spider attacks, she deals X damage to defending player, where X is the number of attacking creatures."
/// X is counted as the ability resolves (CR 508.1k): every creature attacking then, whoever controls it. The defending player
/// is the player she attacks, or the controller of the planeswalker she attacks; if there is none, nothing is dealt.
fn deal_damage_to_defending_player(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = attacking_creatures(g) as u32;
    if let Some(defending) = g.defending_player(item.object) {
        g.damage(item.object, Target::Player(defending), x);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        deal_damage_to_defending_player,
        "Whenever Ghost-Spider attacks, she deals X damage to defending player, where X is the number of attacking creatures.",
    )],
    ..oracle::GHOST_SPIDER_GWEN_STACY
};
