use cantrip_api::*;
use cantrip_mechanics::replacements::BUYBACK;
use cantrip_mechanics::tokens::{self, SAPROLING};
use cantrip_oracle as oracle;

/// "Create a 1/1 green Saproling creature token." (CR 111.1, 701.7): one token under the spell's controller.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], tokens::create_a_saproling),
    // "Buyback {3} ..." (CR 702.27a): BUYBACK sends the card to its owner's hand when the buyback cost is paid.
    kicker: kicker(mana("{3}")),
    replacements: &[BUYBACK],
    ..oracle::SPROUT_SWARM
};

pub static EXTRA: &[&CardDef] = &[&SAPROLING];
