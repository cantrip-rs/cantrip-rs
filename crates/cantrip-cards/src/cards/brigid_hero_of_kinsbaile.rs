use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{T}: Brigid deals 2 damage to each attacking or blocking creature target player controls." (CR 120.3, 506.4). The
/// creatures are those the target controls when the ability resolves; none is dealt damage when the target is gone.
fn deal_damage_to_attackers_and_blockers(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    effects::damage_each_creature_where(g, item, 2, |g, id| {
        g.controller(id) == player && (g.is_attacking(id) || g.is_blocking(id))
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        deal_damage_to_attackers_and_blockers,
        "{T}: Brigid deals 2 damage to each attacking or blocking creature target player controls.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::BRIGID_HERO_OF_KINSBAILE
};
