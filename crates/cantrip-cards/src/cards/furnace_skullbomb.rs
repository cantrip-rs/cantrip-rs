use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Put two oil counters on target artifact or creature you control. Draw a card." (CR 122.1, 121.1): the target is
/// chosen as the ability is activated and is still there to get them, else the ability is countered whole (CR 608.2b).
fn two_oil_counters_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(target) = targets::object(g, item, 0) {
        g.add_counters(target, CounterKind::Oil, 2);
    }
    g.end_sentence();
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{1}").and(SACRIFICE_THIS), |g, item| effects::draw(g, item, 1), "{1}, Sacrifice this artifact: Draw a card."),
        ability(
            cost("{1}{R}").and(SACRIFICE_THIS),
            two_oil_counters_and_draw,
            "{1}{R}, Sacrifice this artifact: Put two oil counters on target artifact or creature you control. Draw a card. Activate only as a sorcery.",
        )
        .targets(&[targets::ARTIFACT_OR_CREATURE_YOU_CONTROL])
        .sorcery_speed(),
    ],
    ..oracle::FURNACE_SKULLBOMB
};
