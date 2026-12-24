use cantrip_api::*;
use cantrip_mechanics::{lands, targets};
use cantrip_oracle as oracle;

/// "Target player activates a mana ability of each land they control. Then that player loses all unspent mana and you add
/// the mana lost this way."
fn drain_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = g.state().target(item, 0).player() else { return Ok(()) };
    lands::activate_a_mana_ability_of_each_land(g, player, item.object)?;
    g.end_sentence();
    // "Then that player loses all unspent mana" (CR 106.4): all of it, whatever its restriction or duration, and none that
    // a rule makes into other mana instead (Horizon Stone, CR 614.1a). "And you add the mana lost this way": that mana itself is
    // put into your pool, with what produced it, its restrictions and its additional effects unchanged (CR 106.13).
    g.give_unspent_mana(player, item.controller);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], drain_power),
    ..oracle::DRAIN_POWER
};
