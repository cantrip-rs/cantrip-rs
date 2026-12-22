use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{effects, targets, the_ring};
use cantrip_oracle as oracle;

/// "target creature an opponent controls gets -3/-3 until end of turn. If that creature is legendary, its controller loses 3 life."
/// The legend check reads the creature before -3/-3 resolves: a creature that dies from it is a new object in the graveyard (CR 400.7),
/// and its controller is read while it is still on the battlefield. An illegal target skips the whole trigger, so no life is lost.
fn shrink_and_drain(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let drain = targets::object(g, item, 0).filter(|&id| g.chars(id).supertypes.legendary).map(|id| g.controller(id));
    effects::target_creature_gets::<-3, -3>(g, item)?;
    if let Some(controller) = drain {
        g.lose_life(controller, 3);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, shrink_and_drain, "When this creature enters, target creature an opponent controls gets -3/-3 until end of turn. If that creature is legendary, its controller loses 3 life.")
            .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS]),
        // It returns this card from the graveyard, so it functions only there (CR 113.6m); the Ring's tempting is what sends it back.
        triggered(the_ring::RING_TEMPTS_YOU, effects::return_this_to_hand, "When the Ring tempts you, return this card from your graveyard to your hand.")
            .functions_in(IN_A_GRAVEYARD),
    ],
    ..oracle::RINGWRAITHS
};
