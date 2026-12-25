use cantrip_api::*;
use cantrip_mechanics::{damage_target, epic, library, targets};
use cantrip_oracle as oracle;

/// "Exile cards from the top of your library until you exile a nonland card. Undying Flames deals damage to any target equal to that
/// card's mana value." (CR 701.13a, 202.3.) No nonland card, no damage. Then epic (CR 702.50a).
fn exile_and_burn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(card) = library::exile_until_any_nonland(g, item.controller, None) {
        let damage = g.mana_value(card);
        damage_target(g, item, 0, damage);
    }
    epic::epic(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::ANY], exile_and_burn), delayed: &[epic::TRIGGER], ..oracle::UNDYING_FLAMES };
