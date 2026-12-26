use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::INSTANT_OR_SORCERY_YOU_CAST};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            INSTANT_OR_SORCERY_YOU_CAST,
            effects::charge_counters_on_self::<1>,
            "Whenever you cast an instant or sorcery spell, put a charge counter on this enchantment.",
        ),
        ability(
            cost("{1}{U}").and(remove_counters(CounterKind::Charge, 2)),
            effects::draw_a_card,
            "{1}{U}, Remove two charge counters from this enchantment: Draw a card.",
        ),
        ability(
            cost("{1}{R}").and(remove_counters(CounterKind::Charge, 5)),
            effects::damage_first_target::<5>,
            "{1}{R}, Remove five charge counters from this enchantment: It deals 5 damage to any target.",
        )
        .targets(&[targets::ANY]),
    ],
    ..oracle::FIREMINDS_RESEARCH
};
