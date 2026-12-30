use cantrip_api::*;
use cantrip_mechanics::{effects, hand::put_tapped_and_attacking, targets, triggers::{ANOTHER_CREATURE_YOU_CONTROL_DIES, THIS_ATTACKS}};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, return target creature card with mana value 2 or less from your graveyard to the battlefield tapped and
/// attacking" (CR 508.4, 603.2, 115.1): the card returned is the one targeted as the trigger goes on the stack, if it is still a creature
/// card in the graveyard as it resolves (CR 608.2b).
fn return_attacking(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    put_tapped_and_attacking(g, card, item.controller, item.object)?;
    Ok(())
}

/// Dauntless Avenger: the back face, the attack trigger above.
pub static BACK: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        return_attacking,
        "Whenever this creature attacks, return target creature card with mana value 2 or less from your graveyard to the battlefield tapped and attacking.",
    )
    .targets(&[targets::CREATURE_CARD_WITH_MANA_VALUE_2_OR_LESS_IN_YOUR_GRAVEYARD])],
    ..oracle::DAUNTLESS_AVENGER
};

/// "When another creature you control dies, transform this creature." (CR 603.2, 701.27a).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        ANOTHER_CREATURE_YOU_CONTROL_DIES,
        effects::transform_self,
        "When another creature you control dies, transform this creature.",
    )],
    back: Some(&BACK),
    ..oracle::BEREAVED_SURVIVOR
};
