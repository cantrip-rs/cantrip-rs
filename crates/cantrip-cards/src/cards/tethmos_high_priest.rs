use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// Heroic: "Whenever you cast a spell that targets this creature, return target creature card with mana value 2 or less from your
/// graveyard to the battlefield." (CR 603.2, 601.2c, 400.7, 115.1). The target is a creature card of mana value 2 or less in the
/// controller's graveyard; with none, the trigger has no target and does nothing.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_CAST_A_SPELL_THAT_TARGETS_THIS,
        effects::return_first_target_to_battlefield,
        "Heroic \u{2014} Whenever you cast a spell that targets this creature, return target creature card with mana value 2 or less from your graveyard to the battlefield.",
    )
    .targets(&[targets::CREATURE_CARD_WITH_MANA_VALUE_2_OR_LESS_IN_YOUR_GRAVEYARD])],
    ..oracle::TETHMOS_HIGH_PRIEST
};
