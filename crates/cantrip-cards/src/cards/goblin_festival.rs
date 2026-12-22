use cantrip_api::*;
use cantrip_mechanics::{choose, damage_target, targets};
use cantrip_oracle as oracle;

/// "{2}: This enchantment deals 1 damage to any target. Flip a coin. If you lose the flip, choose one of your opponents. That
/// player gains control of this enchantment." (CR 705.1, 608.2c). The opponent is no target: the one who flipped chooses as the
/// ability resolves (CR 608.2d), for good (CR 611.2a). Without the enchantment on the battlefield nothing changes hands (CR 400.7).
fn damage_then_flip(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_target(g, item, 0, 1);
    g.end_sentence();
    let won = g.flip_coin(item.controller);
    g.end_sentence();
    if won {
        return Ok(());
    }
    let opponents = g.state().opponents(item.controller).collect();
    if let Some(opponent) = choose::player_about(g, item.controller, item.object, opponents, "GainControlOf", item.object)? {
        g.gain_control(item.object, item.object, opponent, Duration::Indefinite);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}"), damage_then_flip, "{2}: This enchantment deals 1 damage to any target. Flip a coin. If you lose the flip, choose one of your opponents. That player gains control of this enchantment.").targets(&[targets::ANY])],
    ..oracle::GOBLIN_FESTIVAL
};
