use cantrip_api::*;
use cantrip_mechanics::{damage_target, entwine, haste_until_end_of_turn, history, sacrifice_chosen, targets};
use cantrip_oracle as oracle;

/// "Until end of turn, you gain control of target creature and it gains haste." (CR 613.1b, 702.10b): one instruction, and the creature is
/// not untapped.
fn grab(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    instruction(g, |g| {
        g.gain_control(item.object, creature, item.controller, Duration::EndOfTurn);
        haste_until_end_of_turn(g, item.object, creature);
    });
    Ok(())
}

/// "Sacrifice a creature. Grab the Reins deals damage equal to that creature's power to any target." (CR 701.21a, 608.2h): the creature is
/// chosen as the spell resolves, so entwined it may be the one just grabbed (CR 702.42b), and the power is the one it last had on the
/// battlefield. With no creature to sacrifice there is no damage. If only the target of the damage is gone, a creature is sacrificed all
/// the same (CR 608.2b).
fn sacrifice_for_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let sacrificed = sacrifice_chosen(g, item.controller, item.object, 1, |chars| chars.is(CardType::Creature))?;
    g.end_sentence();
    let Some(&creature) = sacrificed.objects().first() else { return Ok(()) };
    let power = history::power_of_sacrificed_permanent(g, creature);
    damage_target(g, item, 0, power.max(0) as u32);
    Ok(())
}

static MODAL: ModalDef = entwine::modal(&[
    mode(grab, "Until end of turn, you gain control of target creature and it gains haste.").targets(&[targets::CREATURE]),
    mode(sacrifice_for_damage, "Sacrifice a creature. Grab the Reins deals damage equal to that creature's power to any target.")
        .targets(&[targets::ANY]),
]);

/// "Entwine {2}{R}" (CR 702.42a).
pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    optional_cost: Some(entwine::cost(cost("{2}{R}"))),
    labels: &["Cast without entwine (choose one)", "Entwine {2}{R} (choose both)"],
    ..oracle::GRAB_THE_REINS
};
