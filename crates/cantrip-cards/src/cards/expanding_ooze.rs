use cantrip_api::*;
use cantrip_mechanics::adapt;
use cantrip_mechanics::effects::plus_one_counter_on_target;
use cantrip_mechanics::modified::MODIFIED_CREATURE_YOU_CONTROL;
use cantrip_mechanics::triggers::THIS_ATTACKS;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{B}{G}"), adapt::adapt_this::<1>, "{B}{G}: Adapt 1."),
        triggered(
            THIS_ATTACKS,
            plus_one_counter_on_target,
            "Whenever this creature attacks, put a +1/+1 counter on target modified creature you control.",
        )
        .targets(&[MODIFIED_CREATURE_YOU_CONTROL]),
    ],
    ..oracle::EXPANDING_OOZE
};
