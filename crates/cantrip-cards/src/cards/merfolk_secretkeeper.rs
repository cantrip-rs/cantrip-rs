use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target player mills four cards." (CR 701.17a): the target player's top four cards go to the graveyard
/// (`effects::target_player_mills`). The Adventure is a sorcery; it is then exiled (CR 716.3d).
pub static VENTURE_DEEPER: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], effects::target_player_mills::<4>),
    ..oracle::VENTURE_DEEPER
};

/// A 0/4 with no abilities: its characteristics come from the content JSON. It can be cast from hand, or from exile after Venture
/// Deeper resolves (CR 716.3d).
pub static CARD: CardDef = CardDef {
    adventure: Some(&VENTURE_DEEPER),
    ..oracle::MERFOLK_SECRETKEEPER
};

pub static EXTRA: &[&CardDef] = &[&VENTURE_DEEPER];
