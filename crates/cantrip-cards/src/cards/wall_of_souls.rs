use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Whenever this creature is dealt combat damage" (CR 120.2, 510.2, 603.2c): the combat damage dealt to it at once, as one trigger
/// for the total. Noncombat damage does not fire it, and the creature is the trigger's subject.
fn combat_to_this(_: &dyn Query, me: &Asker, dealt: &DamageDealt) -> bool {
    dealt.combat && dealt.target == Target::Object(me.source)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_dealt_damage(combat_to_this),
        effects::this_deals_that_much_damage_to_target,
        "Whenever this creature is dealt combat damage, it deals that much damage to target opponent or planeswalker.",
    )
    .targets(&[targets::OPPONENT_OR_PLANESWALKER])
    .damage_amount()],
    ..oracle::WALL_OF_SOULS
};
