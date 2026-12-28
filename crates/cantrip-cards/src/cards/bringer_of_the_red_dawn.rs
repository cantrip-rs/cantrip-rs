use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

const TAKE: Question = Question::new(
    "TakeTargetCreature",
    "untap the targeted creature and take control of it until end of turn?",
    "Untap it, take control of it, and it gains haste",
    "Take it",
    "Don't take",
);

/// "At the beginning of your upkeep, you may untap target creature and gain control of it until end of turn. That creature gains
/// haste until end of turn." (CR 603.5, 611.2a, 613.1b, 702.10): the "may" is asked as the trigger resolves, and the untap, then
/// the control and the haste are the shared effect. With the target no longer legal it does not resolve (CR 608.2b): no question.
fn take_target_creature_until_end_of_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&TAKE))? {
        effects::untap_gain_control_and_haste_until_end_of_turn(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        take_target_creature_until_end_of_turn,
        "At the beginning of your upkeep, you may untap target creature and gain control of it until end of turn. That creature gains haste until end of turn.",
    )
    .targets(&[targets::CREATURE])],
    // "You may pay {W}{U}{B}{R}{G} rather than pay this spell's mana cost" (CR 118.9).
    ways: &[way(cost("{W}{U}{B}{R}{G}"), ZoneKind::Hand, "Pay {W}{U}{B}{R}{G}")],
    ..oracle::BRINGER_OF_THE_RED_DAWN
};
