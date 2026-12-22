use cantrip_api::*;
use cantrip_mechanics::{backup, library, targets::is_permanent_card, triggers};
use cantrip_oracle as oracle;

/// "Backup 3 (CR 702.165a)": the three +1/+1 counters, and for another creature this creature's printed attack trigger below
/// it, until end of turn.
fn backup(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    backup::resolve(g, item, 3, &[], Some(0))
}

/// "Look at the top X cards of your library, where X is its power. You may put a permanent card with mana value X or less from
/// among them onto the battlefield. Put the rest on the bottom of your library in a random order" (CR 608.2c, 608.2h): X is the
/// creature's power as the trigger resolves, 0 for a negative power, and the mana value is the card's in the library (CR 202.3e).
fn look_at_top_by_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = g.chars(item.object).power.unwrap_or(0).max(0) as usize;
    let permanent = move |q: &dyn Query, card: ObjectId| is_permanent_card(&q.chars(card)) && q.mana_value(card) <= x as u32;
    library::look_at_top_onto_battlefield(g, item.controller, item.object, x, 1, "permanent card with mana value X or less", permanent, None, false, library::Rest::BottomRandom)?;
    Ok(())
}

/// "Whenever this creature attacks, look at the top X cards..." (CR 603.2): printed on the card, and granted to another creature
/// by backup as its delayed ability (CR 702.165a).
const ATTACK: AbilityDef = triggered(
    triggers::THIS_ATTACKS,
    look_at_top_by_power,
    "Whenever this creature attacks, look at the top X cards of your library, where X is its power. You may put a permanent card with mana value X or less from among them onto the battlefield. Put the rest on the bottom of your library in a random order.",
);

pub static CARD: CardDef = CardDef {
    abilities: &[backup::trigger("When this creature enters, put three +1/+1 counters on target creature. If that's another creature, it gains the following ability until end of turn.", backup), ATTACK],
    delayed: &[ATTACK],
    ..oracle::EMERGENT_WOODWURM
};
