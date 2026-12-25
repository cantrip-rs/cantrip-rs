use cantrip_api::*;
use cantrip_mechanics::{combat, targets};
use cantrip_oracle as oracle;

/// "All creatures able to block target creature this turn do so." (CR 509.1c, 611.2c): the shared rule with Armed // Dangerous's
/// Dangerous and Destined // Lead's Lead; this card lists the same lasting rule.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], combat::all_creatures_able_to_block_target_do_so),
    lasting_rules: &[combat::ALL_CREATURES_ABLE_TO_BLOCK_IT_DO_SO],
    ..oracle::TAUNTING_CHALLENGE
};
