use cantrip_api::*;
use cantrip_mechanics::{choose, effects};
use cantrip_oracle as oracle;

/// "All creatures get -3/-3 until end of turn. You may cast a spell with mana value 3 or less from your hand without paying its
/// mana cost." (CR 611.2c, 608.2g, 118.9a, 202.3): the free spell is cast as this resolves, before any state-based action, so
/// a creature the first part left with no toughness is still there.
fn resolve(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::pump_all_creatures(g, item.object, -3, -3);
    g.end_sentence();
    choose::may_cast_from_hand_free(g, item.controller, item.object, "", |_, _, way| way.mana_value <= 3)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], resolve), ..oracle::YAHENNIS_EXPERTISE };
