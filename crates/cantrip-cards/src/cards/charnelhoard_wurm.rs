use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature deals damage to an opponent, you may return target card from your graveyard to your hand" (CR 603.2,
/// 120.2): any damage to an opponent counts, combat or not, and the return is the "may" question asked on resolution.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, triggers::this_deals_damage_to_opponent),
        effects::may_return_first_target_to_hand,
        "Whenever this creature deals damage to an opponent, you may return target card from your graveyard to your hand.",
    )
    .targets(&[targets::CARD_IN_YOUR_GRAVEYARD])],
    ..oracle::CHARNELHOARD_WURM
};
