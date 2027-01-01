use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever another artifact or creature you control is put into a graveyard from the battlefield" (CR 700.4, 603.10a), and
/// "{2}{B}, {T}, Remove four oil counters from this artifact: Return target creature card from your graveyard to the
/// battlefield. Activate only as a sorcery." (CR 118.3, 307.5)
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::another_of_types_you_control_dies::<{ triggers::types::CREATURE_OR_ARTIFACT }>),
            effects::counters_on_self::<{ CounterKind::Oil as usize }, 1>,
            "Whenever another artifact or creature you control is put into a graveyard from the battlefield, put an oil counter on this artifact.",
        ),
        ability(
            cost("{2}{B}, {T}").and(remove_counters(CounterKind::Oil, 4)),
            effects::return_first_target_to_battlefield,
            "{2}{B}, {T}, Remove four oil counters from this artifact: Return target creature card from your graveyard to the battlefield. Activate only as a sorcery.",
        )
        .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD])
        .sorcery_speed(),
    ],
    ..oracle::VAT_OF_REBIRTH
};
