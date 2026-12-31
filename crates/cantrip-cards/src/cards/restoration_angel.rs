use cantrip_api::*;
use cantrip_mechanics::{effects, exile_and_return_under, lands, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

const RETURN_IT: Question = Question::new("Exile", "exile the creature and return it under your control?", "It comes back as a new creature", "Exile it", "Leave it");

/// "Target non-Angel creature you control" (CR 115.1, 205.3m), the creature type read through this card's words (CR 612.2).
fn non_angel_creature_you_control(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_not_of_subtype::<{ lands::sub(Subtype::Angel) }>(q, asker, t)
        && matches!(t, Target::Object(id) if q.controller(id) == asker.controller)
}

/// "You may exile target non-Angel creature you control, then return that card to the battlefield under your control." (CR 603.5,
/// 608.2c, 400.7, 110.2a): asked as the ability resolves, if the target is still legal; the card comes back under the ability's
/// controller whoever owns it, and a token does not (CR 111.7).
fn may_exile_and_return(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&RETURN_IT))? {
        exile_and_return_under(g, creature, item.controller)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        may_exile_and_return,
        "When this creature enters, you may exile target non-Angel creature you control, then return that card to the battlefield under your control.",
    )
    .targets(&[target(non_angel_creature_you_control)])],
    ..oracle::RESTORATION_ANGEL
};
