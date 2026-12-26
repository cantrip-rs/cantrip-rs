use cantrip_api::*;
use cantrip_mechanics::{effects, flashback, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], effects::name_a_nonland_card_first_target_discards_all_with_it),
    ways: &[flashback::way(sacrifice(1, targets::filters::creature), "Flashback\u{2014}Sacrifice a creature. (You may cast this card from your graveyard for its flashback cost. Then exile it.)")],
    ..oracle::CABAL_THERAPY
};
