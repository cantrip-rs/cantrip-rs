use cantrip_api::*;
use cantrip_mechanics::{effects, mana};
use cantrip_oracle as oracle;

/// "Put an eon counter on this land. Skip your next turn" (CR 608.2c, 614.10): the turn is skipped even if the land has left the battlefield
/// (the 2009-10-01 ruling).
fn eon_counter_and_skip_your_next_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::counters_on_self::<{ CounterKind::Eon as usize }, 1>(g, item)?;
    effects::you_skip_your_next_turns::<1>(g, item)
}

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[
        mana_ability(TAP, add(Mana::U), "{T}: Add {U}."),
        ability(cost("{U}, {T}"), eon_counter_and_skip_your_next_turn, "{U}, {T}: Put an eon counter on this land. Skip your next turn."),
        ability(
            TAP.and(remove_counters(CounterKind::Eon, 1)).and(RETURN_THIS),
            effects::take_an_extra_turn,
            "{T}, Remove an eon counter from this land and return it to its owner's hand: Take an extra turn after this one.",
        ),
    ],
    ..oracle::MAGOSI_THE_WATERVEIL
};
