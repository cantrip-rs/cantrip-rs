use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "You may put that many charge counters on this artifact" (CR 122.1, 608.2d): as many as the damage dealt to the player. Nothing is
/// asked when they can't be put: the artifact is not on the battlefield any more (CR 400.7, 702.26b), or takes no counters (Solemnity).
fn may_put_that_many_charge_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let damage = item.matched_damage_amount();
    // The question's number is a caption only; every counter is put.
    let asked = Purpose::PutCounters(CounterKind::Charge, u8::try_from(damage).unwrap_or(u8::MAX));
    let can_put = g.is_on_battlefield(item.object) && !g.counters_banned(item.object, g.controller(item.object), CounterKind::Charge);
    if can_put && effects::ask_may(g, item.controller, item.object, asked)? {
        g.add_counters(item.object, CounterKind::Charge, damage as i32);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::YOU_ARE_DEALT_DAMAGE, may_put_that_many_charge_counters, "Whenever you're dealt damage, you may put that many charge counters on this artifact.")
            .damage_amount(),
        ability(
            cost("{2}").and(TAP).and(remove_counters(CounterKind::Charge, 4)),
            effects::gain_life_then_draw::<2, 1>,
            "{2}, {T}, Remove four charge counters from this artifact: You gain 2 life and draw a card.",
        ),
    ],
    ..oracle::ANGELHEART_VIAL
};
