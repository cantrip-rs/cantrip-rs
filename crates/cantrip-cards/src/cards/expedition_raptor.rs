use cantrip_api::*;
use cantrip_mechanics::support;
use cantrip_oracle as oracle;

/// "When this creature enters, support 2." (CR 701.41a): a +1/+1 counter on each of up to two other target creatures, whoever
/// controls them. Together Forever and Generous Patron print support on a permanent the same way.
pub static CARD: CardDef = CardDef {
    abilities: &[support::enters_support::<2>("When this creature enters, support 2.")],
    ..oracle::EXPEDITION_RAPTOR
};
