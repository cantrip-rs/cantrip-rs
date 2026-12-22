use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Tap up to two target creatures. Those creatures don't untap during their controller's next untap step. Draw two cards, then
/// discard a card." With every chosen creature illegal the spell doesn't resolve, so nothing is drawn (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::tap_targets_and_keep_them_tapped(g, item);
    effects::draw_then_discard::<2, 1>(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE.between(0, 2)], effect), ..oracle::SNOW_DAY };
