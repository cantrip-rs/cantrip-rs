use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "You may return target enchantment card from your graveyard to the battlefield" on attack: the same effect and target as Starfield
/// of Nyx's upkeep trigger. The target is chosen as the trigger goes on the stack, and the "may" is asked as it resolves (CR 603.5).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        effects::may_return_first_target_to_battlefield,
        "Whenever this creature attacks, you may return target enchantment card from your graveyard to the battlefield.",
    )
    .targets(&[targets::ENCHANTMENT_CARD_IN_YOUR_GRAVEYARD])],
    ..oracle::SILENT_SENTINEL
};
