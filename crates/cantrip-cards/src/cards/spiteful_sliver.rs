use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics, targets, triggers::THIS_TAKES_DAMAGE};
use cantrip_oracle as oracle;

/// "Sliver creatures you control have "Whenever this creature is dealt damage, it deals that much damage to target player or
/// planeswalker."" (CR 603.2, 120.3, 603.10a): the amount is the damage that triggered it (`.damage_amount()`), dealt by the
/// creature that has the ability, to the target chosen when the trigger goes on the stack.
pub static CARD: CardDef = CardDef {
    delayed: &[triggered(
        THIS_TAKES_DAMAGE,
        effects::this_deals_that_much_damage_to_target,
        "Whenever this creature is dealt damage, it deals that much damage to target player or planeswalker.",
    )
    .damage_amount()
    .targets(&[targets::PLAYER_OR_PLANESWALKER])],
    statics: &[static_ability(
        Layer::Ability,
        statics::your_creatures_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
        statics::grant_delayed_ability,
        "Sliver creatures you control have \"Whenever this creature is dealt damage, it deals that much damage to target player or planeswalker.\"",
    )],
    ..oracle::SPITEFUL_SLIVER
};
