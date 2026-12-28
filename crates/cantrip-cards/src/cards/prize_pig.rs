use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "Put that many ribbon counters on this creature. Then if there are three or more ribbon counters on this creature, remove those
/// counters and untap it" (CR 122.1, 608.2c, 701.26b): the counters there are read once the new ones are on it, and every one of them
/// comes off (the ruling), however many more than three. One that has left the battlefield gets none, and nothing untaps.
fn ribbons(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let pig = item.object;
    g.add_counters(pig, CounterKind::Ribbon, item.data[0] as i32);
    g.end_sentence();
    let counters = g.obj(pig).counters(CounterKind::Ribbon);
    if counters >= 3 {
        g.remove_counters(pig, CounterKind::Ribbon, counters);
        g.untap(pig);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOU_GAIN_LIFE,
            ribbons,
            "Whenever you gain life, put that many ribbon counters on this creature. Then if there are three or more ribbon counters on this creature, remove those counters and untap it.",
        ),
        mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color."),
    ],
    ..oracle::PRIZE_PIG
};
