use cantrip_api::*;
use cantrip_mechanics::{effects, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "As long as it has three or more oil counters on it" (CR 122.1, 604.1).
fn itself_with_three_oil_counters(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    source == affected && q.state().obj(source).counters(CounterKind::Oil) >= 3
}

/// "Exile target card from a graveyard and put an oil counter on this creature" (CR 608.2b-c): an illegal target and the
/// ability doesn't resolve, so no counter (the ruling); the counter goes only on the permanent that triggered (CR 400.7).
fn exile_then_oil(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::exile_first_target(g, item)?;
    g.end_sentence();
    effects::counters_on_self::<{ CounterKind::Oil as usize }, 1>(g, item)
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        itself_with_three_oil_counters,
        statics::plus_pt::<3, 0>,
        "This creature gets +3/+0 as long as it has three or more oil counters on it.",
    )],
    abilities: &[
        mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color."),
        triggered(
            triggers::THIS_BECOMES_TAPPED,
            exile_then_oil,
            "Whenever this creature becomes tapped, exile target card from a graveyard and put an oil counter on this creature.",
        )
        .targets(&[targets::CARD_IN_A_GRAVEYARD]),
    ],
    ..oracle::ARMORED_SCRAPGORGER
};
