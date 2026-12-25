use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Two mana of different colors" (CR 105.1, 106.1a): the ten pairs of two colors.
const TWO_COLORS: &[ManaPool] = &[
    ManaPool([1, 1, 0, 0, 0, 0]),
    ManaPool([1, 0, 1, 0, 0, 0]),
    ManaPool([1, 0, 0, 1, 0, 0]),
    ManaPool([1, 0, 0, 0, 1, 0]),
    ManaPool([0, 1, 1, 0, 0, 0]),
    ManaPool([0, 1, 0, 1, 0, 0]),
    ManaPool([0, 1, 0, 0, 1, 0]),
    ManaPool([0, 0, 1, 1, 0, 0]),
    ManaPool([0, 0, 1, 0, 1, 0]),
    ManaPool([0, 0, 0, 1, 1, 0]),
];

/// "Roll a d20. 1—9 | Put a component counter on this artifact. 10—20 | Put two component counters on this artifact." (CR 706.3).
fn roll_for_components(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let counters = match g.roll_die(item.controller, 20).result {
        1..=9 => 1,
        10..=20 => 2,
        _ => return Ok(()),
    };
    if g.is_on_battlefield(item.object) {
        g.add_counters(item.object, CounterKind::Component, counters);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(
            TAP.and(remove_counters(CounterKind::Component, 1)),
            add_one_bundle_of(TWO_COLORS, 0),
            "{T}, Remove a component counter from this artifact: Add two mana of different colors.",
        ),
        ability(
            TAP,
            roll_for_components,
            "{T}: Roll a d20.\n1\u{2014}9 | Put a component counter on this artifact.\n10\u{2014}20 | Put two component counters on this artifact.",
        ),
    ],
    labels: &["Add {W}{U}", "Add {W}{B}", "Add {W}{R}", "Add {W}{G}", "Add {U}{B}", "Add {U}{R}", "Add {U}{G}", "Add {B}{R}", "Add {B}{G}", "Add {R}{G}"],
    ..oracle::COMPONENT_POUCH
};
