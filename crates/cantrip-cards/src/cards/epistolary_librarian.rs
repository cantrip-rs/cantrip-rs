use cantrip_api::*;
use cantrip_mechanics::{choose, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, you may cast a spell with mana value X or less from your hand without paying its mana cost,
/// where X is the number of attacking creatures" (CR 508.1k, 608.2g, 118.9): X is counted as the ability resolves, and the
/// spell they cast is judged by its own mana value, an Adventure's or a split card's half by that half's (CR 202.3).
fn may_cast_spell_up_to_attacking_creatures_free(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = cantrip_mechanics::attacking_creatures(g) as u32;
    choose::may_cast_from_hand_free(g, item.controller, item.object, "", |_, _, way| way.mana_value <= x)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        may_cast_spell_up_to_attacking_creatures_free,
        "Veil of Time \u{2014} Whenever this creature attacks, you may cast a spell with mana value X or less from your hand without paying its mana cost, where X is the number of attacking creatures.",
    )],
    ..oracle::EPISTOLARY_LIBRARIAN
};
