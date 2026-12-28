use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, grant_flashback, statics, targets, triggers};
use cantrip_oracle as oracle;

/// The ability the enchanted creature is given is its own (CR 113.6, 613.1f): its controller puts it on the stack, chooses the
/// target and may cast the card, and "your graveyard" is theirs. "Gets +1/+1 and has ..." is one sentence in two layers
/// (CR 613.6).
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE_YOU_CONTROL),
    delayed: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
        grant_flashback,
        "Whenever this creature deals combat damage to a player, target instant or sorcery card in your graveyard gains flashback until end of turn. The flashback cost is equal to its mana cost.",
    )
    .targets(&[targets::INSTANT_OR_SORCERY_IN_YOUR_GRAVEYARD])],
    statics: &[
        static_ability(Layer::Ability, attached_object, statics::grant_delayed_ability, "Enchanted creature gets +1/+1 and has \"Whenever this creature deals combat damage to a player, target instant or sorcery card in your graveyard gains flashback until end of turn.\""),
        static_ability(Layer::PtModify, attached_object, statics::plus_pt::<1, 1>, "Enchanted creature gets +1/+1 and has \"Whenever this creature deals combat damage to a player, target instant or sorcery card in your graveyard gains flashback until end of turn.\"").continues(),
    ],
    ..oracle::LOST_IN_MEMORIES
};
