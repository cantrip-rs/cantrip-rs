use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Inferno of the Star Mounts gets +1/+0 until end of turn. When its power becomes 20 this way, it deals 20 damage to any
/// target." (CR 603.12): the second ability triggers only if this pump is what took the power from something else to exactly 20
/// (the rulings, 2021-07-23): not past 20, and not where the pump changed nothing about the power (a switched power and
/// toughness), and not where the Inferno has left the battlefield, which the pump changes nothing of. Its target is chosen as it goes on the stack.
fn firebreathe(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let this = item.object;
    let before = g.chars(this).power;
    effects::this_gets::<1, 0>(g, item)?;
    if before != Some(20) && g.chars(this).power == Some(20) {
        let card = g.card_id(&CARD);
        g.reflexive_trigger(this, item.controller, AbilityRef::delayed(card, 0), Target::None);
    }
    Ok(())
}

/// Flying, haste and "This spell can't be countered" are the core keywords of the card's JSON.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{R}"),
        firebreathe,
        "{R}: Inferno of the Star Mounts gets +1/+0 until end of turn. When its power becomes 20 this way, it deals 20 damage to any target.",
    )],
    delayed: &[delayed_trigger(effects::damage_first_target::<20>, "When its power becomes 20 this way, it deals 20 damage to any target.")
        .targets(&[targets::ANY])],
    ..oracle::INFERNO_OF_THE_STAR_MOUNTS
};
