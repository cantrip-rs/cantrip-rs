use cantrip_api::*;
use cantrip_mechanics::{lands, myriad, targets, triggers::BEGINNING_OF_YOUR_COMBAT};
use cantrip_oracle as oracle;

/// "Another target Elemental you control gains myriad until end of turn" (CR 611.2a, 702.116a): myriad is the card's delayed
/// ability 1 (`myriad::TRIGGER`) given to the target until the cleanup step, its token exile the delayed ability 0
/// (`myriad::EXILE`). A creature that already has myriad gets a second instance, which triggers on its own (CR 702.116b).
fn gains_myriad(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let this = g.card_id(&CARD);
    g.add_effect(item.object, creature, EffectKind::AddAbility(AbilityRef::delayed(this, 1)), Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    delayed: &[myriad::EXILE, myriad::TRIGGER],
    abilities: &[triggered(
        BEGINNING_OF_YOUR_COMBAT,
        gains_myriad,
        "At the beginning of combat on your turn, another target Elemental you control gains myriad until end of turn.",
    )
    .targets(&[target(targets::another_permanent_of_subtype_you_control::<{ lands::sub(Subtype::Elemental) }>)])],
    ..oracle::MASS_OF_MYSTERIES
};
