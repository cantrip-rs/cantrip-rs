use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Rolling Earthquake deals X damage to each creature without horsemanship and each player." (CR 120.3, 702.31): one damage
/// event for all of them.
fn quake(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_creature_where_and_each_player(g, item, item.x, |g, id| !g.chars(id).keywords.has(Keyword::Horsemanship));
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], quake), ..oracle::ROLLING_EARTHQUAKE };
