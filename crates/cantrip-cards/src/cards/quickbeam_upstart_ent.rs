use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, triggers};
use cantrip_oracle as oracle;

/// "Up to two target creatures each get +2/+2 and gain trample until end of turn." (CR 611.2a, 608.2b)
fn targets_get_two_two_and_trample(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::targets_get_and_gain(g, item, 2, 2, Keyword::Trample)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_of_subtype_you_control_enters::<{ lands::sub(Subtype::Treefolk) }>),
        targets_get_two_two_and_trample,
        "Whenever Quickbeam or another Treefolk you control enters, up to two target creatures each get +2/+2 and gain trample until end of turn.",
    )
    .targets(&[targets::CREATURE.between(0, 2)])],
    ..oracle::QUICKBEAM_UPSTART_ENT
};
