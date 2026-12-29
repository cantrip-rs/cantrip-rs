use cantrip_api::*;
use cantrip_mechanics::{effects, lands, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_of_subtype_you_control_enters::<{ lands::sub(Subtype::Ally) }>),
        effects::may_put_a_counter_on_this::<{ CounterKind::PlusOne as usize }>,
        "Whenever this creature or another Ally you control enters, you may put a +1/+1 counter on this creature.",
    )],
    ..oracle::HADA_FREEBLADE
};
