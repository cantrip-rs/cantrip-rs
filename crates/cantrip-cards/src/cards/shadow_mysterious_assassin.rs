use cantrip_api::*;
use cantrip_mechanics::select::{self, up_to, Selection};
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "You may sacrifice another nonland permanent. If you do, draw two cards and each opponent loses life equal to the mana
/// value of the sacrificed permanent." (CR 701.21a, 608.2c, 608.2h, 202.3): asked as this resolves; the mana value is that of
/// the permanent as it last existed on the battlefield (X is 0), tokens included.
fn throw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = Selection::new(up_to(1)).with(select::ANOTHER_PERMANENT).with(select::NONLAND).called("other nonland permanent");
    let left = effects::may_sacrifice(g, item.controller, item.object, rule)?;
    let Some(&sacrificed) = left.permanents().first() else { return Ok(()) };
    let value = g.mana_value(sacrificed) as i32;
    g.end_sentence();
    effects::draw(g, item, 2)?;
    g.each_opponent_loses_life(item.controller, value);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        throw,
        "Throw \u{2014} Whenever Shadow deals combat damage to a player, you may sacrifice another nonland permanent. If you do, draw two cards and each opponent loses life equal to the mana value of the sacrificed permanent.",
    )],
    ..oracle::SHADOW_MYSTERIOUS_ASSASSIN
};
