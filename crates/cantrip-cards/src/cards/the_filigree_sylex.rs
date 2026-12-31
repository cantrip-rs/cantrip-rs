use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Permanents you control", whose oil counters may be removed to pay (CR 118.3, 122.1): the Sylex itself too.
fn your_permanent(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.controller(id) == asker.controller
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, effects::counters_on_self::<{ CounterKind::Oil as usize }, 1>, "{T}: Put an oil counter on The Filigree Sylex."),
        ability(
            TAP.and(SACRIFICE_THIS),
            effects::destroy_each_nonland_permanent_with_mana_value_of_counters::<{ CounterKind::Oil as usize }>,
            "{T}, Sacrifice The Filigree Sylex: Destroy each nonland permanent with mana value equal to the number of oil counters on The Filigree Sylex.",
        ),
        ability(
            TAP.and(remove_kind_counters_among(CounterKind::Oil, 10, your_permanent)).and(SACRIFICE_THIS),
            effects::damage_first_target::<10>,
            "{T}, Remove ten oil counters from among permanents you control and sacrifice The Filigree Sylex: It deals 10 damage to any target.",
        )
        .targets(&[targets::ANY]),
    ],
    ..oracle::THE_FILIGREE_SYLEX
};
