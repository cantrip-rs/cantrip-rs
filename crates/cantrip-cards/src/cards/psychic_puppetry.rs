use cantrip_api::*;
use cantrip_mechanics::{choose, targets};
use cantrip_oracle as oracle;

/// "You may tap or untap target permanent" (CR 701.26), asked by this card's own labels (`StackItem::ability`).
fn may_tap_or_untap_its_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    choose::may_tap_or_untap_target(g, item, item.ability.card)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PERMANENT], may_tap_or_untap_its_target),
    splice: Some(Splice::onto_arcane(cost("{U}"))),
    labels: choose::TAP_OR_UNTAP,
    ..oracle::PSYCHIC_PUPPETRY
};
