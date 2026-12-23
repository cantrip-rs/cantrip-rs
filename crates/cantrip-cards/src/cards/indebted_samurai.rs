use cantrip_api::*;
use cantrip_mechanics::{bushido, effects, lands, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        bushido::trigger::<1>("Bushido 1 (Whenever this creature blocks or becomes blocked, it gets +1/+1 until end of turn.)"),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::of_subtype_you_control_dies::<{ lands::sub(Subtype::Samurai) }>),
            effects::may_put_a_counter_on_this::<{ CounterKind::PlusOne as usize }>,
            "Whenever a Samurai you control dies, you may put a +1/+1 counter on this creature.",
        ),
    ],
    ..oracle::INDEBTED_SAMURAI
};
