use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Surveil 4. When you do, ..." (CR 701.25a, 603.12): the surveil is done as the enters ability resolves, and the reflexive ability it
/// triggers chooses its target only then, with the cards already seen. It triggers however few cards there were to look at (Dream
/// Eater's ruling, 2018-10-05).
fn surveil_4_then_when_you_do(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::surveil(g, item, 4)?;
    let this = g.card_id(&CARD);
    g.reflexive_trigger(item.object, item.controller, AbilityRef::delayed(this, 0), Target::None);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        surveil_4_then_when_you_do,
        "When this creature enters, surveil 4. When you do, you may return target nonland permanent an opponent controls to its owner's hand.",
    )],
    delayed: &[delayed_trigger(
        effects::may_return_first_target_to_hand,
        "When you do, you may return target nonland permanent an opponent controls to its owner's hand.",
    )
    .targets(&[targets::NONLAND_PERMANENT_AN_OPPONENT_CONTROLS])],
    ..oracle::DREAM_EATER
};
