use cantrip_api::*;
use cantrip_mechanics::crew::crew;
use cantrip_mechanics::{effects, select, triggers};
use cantrip_oracle as oracle;

/// "Whenever this Vehicle attacks, you may sacrifice another artifact or creature. If you do, put a +1/+1 counter on this Vehicle and
/// it gains menace until end of turn" (CR 603.2, 701.21a, 122.1, 611.2).
fn sacrifice_for_counter_and_menace(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = select::another_creature_or_artifact_permanents(select::up_to(1));
    if effects::may_sacrifice(g, item.controller, item.object, rule)?.is_empty() {
        return Ok(());
    }
    effects::plus_one_counter_on_this(g, item)?;
    effects::this_gains_until_end_of_turn(g, item, Keyword::Menace)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ATTACKS,
            sacrifice_for_counter_and_menace,
            "Whenever this Vehicle attacks, you may sacrifice another artifact or creature. If you do, put a +1/+1 counter on this Vehicle and it gains menace until end of turn.",
        ),
        crew(2, "Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes an artifact creature until end of turn.)"),
    ],
    ..oracle::MUKOTAI_SOULRIPPER
};
