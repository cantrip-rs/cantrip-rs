use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Target player gains 5 life, Inspired Ultimatum deals 5 damage to any target, then you draw five cards." (CR 608.2b, 608.2c): both
/// targets are judged once, before any of it is done; each that is legal gets its part, and you draw five as long as the spell resolves.
fn target_player_gains_five_then_five_damage_then_you_draw_five(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let player = targets::player(g, item, 0);
    let damaged = g.target_legal(item, 1).then(|| g.state().target(item, 1));
    if let Some(player) = player {
        g.gain_life(player, 5);
    }
    if let Some(target) = damaged {
        g.damage(item.object, target, 5);
    }
    g.end_sentence();
    g.draw(item.controller, 5);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER, targets::ANY], target_player_gains_five_then_five_damage_then_you_draw_five),
    ..oracle::INSPIRED_ULTIMATUM
};
