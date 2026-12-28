use cantrip_api::*;
use cantrip_mechanics::{effects, greatest_number_sharing_a_creature_type, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "If you control three or more creatures that share a creature type" (CR 603.4, 205.3m): one of its controller's creature types is on at
/// least three of their creatures. Asked as the ability triggers and again as it resolves.
fn control_three_creatures_sharing_a_type(q: &dyn Query, asker: &Asker) -> bool {
    greatest_number_sharing_a_creature_type(q, asker.controller) >= 3
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::plus_one_counter_on_this_and_scry::<1>,
        "When this creature enters, if you control three or more creatures that share a creature type, put a +1/+1 counter on this creature, then scry 1.",
    )
    .condition(control_three_creatures_sharing_a_type)],
    ..oracle::LITTJARA_KINSEEKERS
};
