use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Put target card from a graveyard on top of its owner's library." (CR 400.3): a card in any player's graveyard, to the
/// top of the library of its owner. Its {G/P} is paid with {G} or 2 life, announced as it is cast (CR 107.4f, 601.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CARD_IN_A_GRAVEYARD], effects::put_first_target_on_top_of_library),
    ..oracle::NOXIOUS_REVIVAL
};
