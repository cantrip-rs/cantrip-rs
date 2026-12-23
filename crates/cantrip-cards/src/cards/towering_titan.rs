use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Sacrifice a creature with defender" cost filter: a creature you control with defender (CR 702.3a).
fn creature_you_control_with_defender(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).is(CardType::Creature) && q.chars(id).has(Keyword::Defender) && q.controller(id) == asker.controller
}

/// "This creature enters with X +1/+1 counters on it, where X is the total toughness of other creatures you control" (CR 614.1c,
/// 122.6, 107.1b): the controller's creatures on the battlefield as it enters, so neither this one nor any that enters at the same
/// time; a total below zero puts none on it.
fn enters_with_total_toughness_of_other_creatures(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    let total = cantrip_mechanics::total_toughness_of_creatures_you_control(&*g, entering.controller);
    entering.counters[CounterKind::PlusOne as usize] += total.max(0) as i32;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        sacrifice(1, creature_you_control_with_defender),
        effects::all_creatures_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::Trample]).0 }>,
        "Sacrifice a creature with defender: All creatures gain trample until end of turn.",
    )],
    enters: Some(enters_with_total_toughness_of_other_creatures),
    ..oracle::TOWERING_TITAN
};
