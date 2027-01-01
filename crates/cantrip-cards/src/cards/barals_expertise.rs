use cantrip_api::*;
use cantrip_mechanics::{choose, targets};
use cantrip_oracle as oracle;

/// "Return up to three target artifacts and/or creatures to their owners' hands. You may cast a spell with mana value 4 or less
/// from your hand without paying its mana cost." (CR 608.2b-c, 608.2g, 118.9): the targets still legal go at once, and the spell
/// is cast as this resolves, a card just returned among them.
fn return_them_then_cast(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let permanents = targets::legal_objects(g, item);
    g.return_to_hand(&permanents);
    g.end_sentence();
    choose::may_cast_from_hand_free(g, item.controller, item.object, "", |_, _, way| way.mana_value <= 4)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT_OR_CREATURE.between(0, 3)], return_them_then_cast),
    ..oracle::BARALS_EXPERTISE
};
