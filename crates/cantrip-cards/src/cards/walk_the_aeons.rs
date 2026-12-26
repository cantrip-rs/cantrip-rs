use cantrip_api::*;
use cantrip_mechanics::replacements::BUYBACK;
use cantrip_mechanics::{effects, kicker, lands, targets};
use cantrip_oracle as oracle;

/// "Buyback—Sacrifice three Islands. (You may sacrifice three Islands in addition to any other costs as you cast this spell.
/// If you do, put this card into your hand as it resolves.)" (CR 702.27a, 118.8): a non-mana buyback cost, paid with the other
/// costs. "Island" is a word of the spell's text (CR 612.2).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], effects::target_player_takes_extra_turns::<1>),
    optional_cost: Some(kicker::non_mana(sacrifice(3, targets::filters::land_type::<{ lands::sub(Subtype::Island) }>))),
    labels: &["Cast without buyback", "Buyback\u{2014}Sacrifice three Islands"],
    replacements: &[BUYBACK],
    ..oracle::WALK_THE_AEONS
};
