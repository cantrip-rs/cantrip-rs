use cantrip_api::*;
use cantrip_mechanics::{cipher, effects, targets};
use cantrip_oracle as oracle;

/// "You may cast target instant or sorcery card from an opponent's graveyard without paying its mana cost. If that spell would be
/// put into their graveyard, exile it instead. Cipher" (CR 608.2g, 118.9, 614.1a, 702.99a): the cast, then the encoding, with the
/// spell it cast still waiting on the stack.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::may_cast_first_target_free_exiling_it(g, item)?;
    cipher::encode(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::INSTANT_OR_SORCERY_CARD_IN_AN_OPPONENTS_GRAVEYARD], effect),
    statics: &[cipher::STATIC],
    delayed: &[cipher::TRIGGER],
    ..oracle::ARCANE_HEIST
};
