use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "You may cast target instant or sorcery card from an opponent's graveyard without paying its mana cost." (CR 608.2g, 118.9):
/// cast as this resolves, whatever its timing; the card goes where the rules say afterwards, its owner's graveyard.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::INSTANT_OR_SORCERY_CARD_IN_AN_OPPONENTS_GRAVEYARD], |g, item| {
        effects::may_cast_first_target(g, item, Some(ManaCost::ZERO), false, ExileInstead::Never)
    }),
    ..oracle::MEMORY_PLUNDER
};
