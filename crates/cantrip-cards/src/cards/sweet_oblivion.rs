use cantrip_api::*;
use cantrip_mechanics::{effects, escape, targets};
use cantrip_oracle as oracle;

/// "Target player mills four cards." (CR 701.17a, 608.2b): the player it targets, if still legal as it resolves. Escape
/// (CR 702.138a) only changes what it costs and where it is cast from; the mill is the same.
pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef { targets: &[targets::PLAYER], effect: effects::target_player_mills::<4> }),
    ways: &[escape::way(mana("{3}{U}"), 4, "Escape—{3}{U}, Exile four other cards from your graveyard")],
    ..oracle::SWEET_OBLIVION
};
