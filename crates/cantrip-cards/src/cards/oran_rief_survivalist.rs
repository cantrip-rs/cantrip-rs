use cantrip_api::*;
use cantrip_mechanics::{effects, lands, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature or another Ally you control enters, you may put a +1/+1 counter on this creature." It is a trigger on
/// entering (CR 603.6a) about this creature or another Ally of yours, the subtype read from the permanent that entered. The counter
/// is optional, chosen as the ability resolves (CR 608.2d), so declining leaves the creature as it was. Counters are CR 122.1.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_of_subtype_you_control_enters::<{ lands::sub(Subtype::Ally) }>),
        effects::may_put_a_counter_on_this::<{ CounterKind::PlusOne as usize }>,
        "Whenever this creature or another Ally you control enters, you may put a +1/+1 counter on this creature.",
    )],
    ..oracle::ORAN_RIEF_SURVIVALIST
};
