use cantrip_api::*;
use cantrip_mechanics::{card_types, effects, lands, targets, untapped_you_control};
use cantrip_oracle as oracle;

/// "Tap an untapped blue creature you control" (CR 602.2b, 105.2): an untapped creature you control that is blue, the color
/// read through the source's own text (CR 612.2).
fn untapped_blue_creature_you_control(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    untapped_you_control::<{ card_types(&[CardType::Creature]) }>(q, asker, id)
        && q.chars(id).colors.has(q.words(asker.source).color(Color::Blue))
}

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_counters::<{ CounterKind::Polyp as usize }, 4>),
    abilities: &[
        ability(
            sacrifice(1, targets::filters::land_type::<{ lands::sub(Subtype::Island) }>),
            effects::counters_on_self::<{ CounterKind::Polyp as usize }, 2>,
            "Sacrifice an Island: Put two polyp counters on this enchantment.",
        ),
        ability(
            cost("{U}").and(tap_untapped(1, untapped_blue_creature_you_control)).and(remove_counters(CounterKind::Polyp, 1)),
            effects::put_counters_on_target::<{ CounterKind::Plus0Plus1 as usize }, 1>,
            "{U}, Tap an untapped blue creature you control, Remove a polyp counter from this enchantment: Put a +0/+1 counter on target creature.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::CORAL_REEF
};
