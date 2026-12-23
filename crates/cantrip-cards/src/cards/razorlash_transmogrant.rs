use cantrip_api::*;
use cantrip_mechanics::{effects, nonbasic_lands_controlled};
use cantrip_oracle as oracle;

/// "This ability costs {4} less to activate if an opponent controls four or more nonbasic lands" (CR 601.2f, 602.2b): asked as the
/// ability is activated, true while any opponent of its controller controls four or more nonbasic lands now. Generic mana only.
fn costs_four_less_if_an_opponent_controls_four_nonbasic_lands(q: &dyn Query, asker: &Asker, _: Costed, _: &[Target]) -> CostDelta {
    for opponent in q.state().opponents(asker.controller) {
        if nonbasic_lands_controlled(q, opponent) >= 4 {
            return CostDelta::less(4);
        }
    }
    CostDelta::NONE
}

pub static CARD: CardDef = CardDef {
    // "This creature can't block." (CR 604.1, 509.1b)
    keywords: Keywords::of(&[Keyword::CantBlock]),
    abilities: &[ability(
        cost("{4}{B}{B}"),
        effects::return_this_card_with_counters::<{ CounterKind::PlusOne as usize }, 1, false>,
        "{4}{B}{B}: Return this card from your graveyard to the battlefield with a +1/+1 counter on it. This ability costs {4} less to activate if an opponent controls four or more nonbasic lands.",
    )
    .from(ZoneKind::Graveyard)
    .cost_change(costs_four_less_if_an_opponent_controls_four_nonbasic_lands)],
    ..oracle::RAZORLASH_TRANSMOGRANT
};
