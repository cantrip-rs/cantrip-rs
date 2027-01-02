use cantrip_api::*;
use cantrip_mechanics::{combat, targets};
use cantrip_oracle as oracle;

/// "All creatures able to block this creature do so" (CR 509.1c) is a block requirement of the creature itself, as Treeshaker
/// Chimera prints it. The channel ability is the same rule about a target creature for this turn (CR 611.2c), so the card lists
/// `ALL_CREATURES_ABLE_TO_BLOCK_IT_DO_SO` as its lasting rule, as Taunting Challenge does; it works from hand only, and the card is
/// discarded as the cost.
pub static CARD: CardDef = CardDef {
    block_requirements: &[combat::all_creatures_able_to_block_this_do_so],
    lasting_rules: &[combat::ALL_CREATURES_ABLE_TO_BLOCK_IT_DO_SO],
    abilities: &[ability(
        cost("{2}{G}{G}").and(DISCARD_THIS),
        combat::all_creatures_able_to_block_target_do_so,
        "Channel \u{2014} {2}{G}{G}, Discard this card: All creatures able to block target creature this turn do so.",
    )
    .targets(&[targets::CREATURE])
    .from(ZoneKind::Hand)],
    ..oracle::SHINEN_OF_LIFES_ROAR
};
