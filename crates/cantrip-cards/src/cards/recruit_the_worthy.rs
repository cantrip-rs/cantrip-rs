use cantrip_api::*;
use cantrip_mechanics::replacements::BUYBACK;
use cantrip_mechanics::tokens::{self, SOLDIER};
use cantrip_oracle as oracle;

/// "Buyback {3} (You may pay an additional {3} as you cast this spell. If you do, put this card into your hand as it
/// resolves.)" (CR 702.27a): the buyback cost is paid, so BUYBACK sends the card to its owner's hand instead of the graveyard.
/// The spell's "Create a 1/1 white Soldier creature token." (CR 111.1, 701.7) is `tokens::create_a_soldier`.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], tokens::create_a_soldier),
    kicker: kicker(mana("{3}")),
    replacements: &[BUYBACK],
    ..oracle::RECRUIT_THE_WORTHY
};

pub static EXTRA: &[&CardDef] = &[&SOLDIER];
