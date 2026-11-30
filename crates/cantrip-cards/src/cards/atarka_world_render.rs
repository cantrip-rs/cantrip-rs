use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::you_attack_with_a_creature_of_subtype;
use cantrip_mechanics::lands;
use cantrip_oracle as oracle;

/// "It gains double strike until end of turn" (CR 702.4a, 611.2a): the attacking Dragon the trigger is about (its subject),
/// which gains it only if it is still the object it was.
fn subject_gains_double_strike(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(creature) = item.subject {
        effects::gain_until_end_of_turn(g, item.object, creature, Keyword::DoubleStrike);
    }
    Ok(())
}

/// "Whenever a Dragon you control attacks, it gains double strike until end of turn" (CR 508.1m, 603.2, 702.4a, 611.2a): each
/// attacking Dragon of its controller's, Atarka included, triggers once; "Dragon" is read through the words of Atarka's text
/// (CR 612).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, you_attack_with_a_creature_of_subtype::<{ lands::sub(Subtype::Dragon) }>),
        subject_gains_double_strike,
        "Whenever a Dragon you control attacks, it gains double strike until end of turn.",
    )],
    ..oracle::ATARKA_WORLD_RENDER
};
