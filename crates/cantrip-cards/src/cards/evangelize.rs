use cantrip_api::*;
use cantrip_mechanics::replacements::BUYBACK;
use cantrip_mechanics::targets;
use cantrip_mechanics::targets::filters;
use cantrip_oracle as oracle;

/// "Target creature of an opponent's choice they control" (CR 115.1, 601.7a): a creature the opponent who chooses
/// the target controls, that opponent being the slot's (`Query::slot_opponent`), as it is chosen and as it resolves.
fn creature_the_choosing_opponent_controls(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::controlled_by_slot_opponent(q, id) && filters::creature(q, asker, id))
}

/// "Gain control of target creature of an opponent's choice they control." (CR 611.2a): control of the creature
/// changes with no duration, so it stays under the spell's controller's control.
fn gain_control_of_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.gain_control(item.object, creature, item.controller, Duration::Indefinite);
    Ok(())
}

/// "Buyback {2}{W}{W} (You may pay an additional {2}{W}{W} as you cast this spell. If you do, put this card into your hand as
/// it resolves.)" (CR 702.27a): the buyback cost is paid, so BUYBACK sends the card to its owner's hand instead of the graveyard.
pub static CARD: CardDef = CardDef {
    spell: spell(
        &[target(creature_the_choosing_opponent_controls).of_an_opponents_choice()],
        gain_control_of_it,
    ),
    kicker: kicker(mana("{2}{W}{W}")),
    replacements: &[BUYBACK],
    ..oracle::EVANGELIZE
};
