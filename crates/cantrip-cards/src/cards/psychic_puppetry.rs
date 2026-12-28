use cantrip_api::*;
use cantrip_mechanics::{choose, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PERMANENT], choose::may_tap_or_untap_its_target),
    splice: Some(Splice::onto_arcane(cost("{U}"))),
    labels: choose::TAP_OR_UNTAP,
    ..oracle::PSYCHIC_PUPPETRY
};
