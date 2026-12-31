use cantrip_api::*;
use cantrip_mechanics::{double, effects, triggers::MAGECRAFT};
use cantrip_oracle as oracle;

/// "Magecraft — Whenever you cast or copy an instant or sorcery spell, put a +1/+1 counter on this creature." (CR 207.2c, 603.2,
/// 122.1): `effects::plus_one_counter_on_this`, the counter on the creature as the trigger resolves.
///
/// "{4}{G}{G}: Double the number of +1/+1 counters on this creature." (CR 602.2, 701.10e): the ability puts as many more +1/+1
/// counters on this creature as it already has, as it resolves. Solarion, with a {T} cost, does the same.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(MAGECRAFT, effects::plus_one_counter_on_this, "Magecraft \u{2014} Whenever you cast or copy an instant or sorcery spell, put a +1/+1 counter on this creature."),
        ability(
            Cost::mana(mana("{4}{G}{G}")),
            |g, item| {
                double::counters(g, &[item.object], CounterKind::PlusOne);
                Ok(())
            },
            "{4}{G}{G}: Double the number of +1/+1 counters on this creature.",
        ),
    ],
    ..oracle::DRAGONSGUARD_ELITE
};
