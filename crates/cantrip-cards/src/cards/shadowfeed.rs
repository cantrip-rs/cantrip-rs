use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Exile target card from a graveyard. You gain 3 life." (CR 119.3): the card leaves the graveyard, then you gain 3. The
/// target can be a card in any graveyard, yours or an opponent's; a target that is no longer legal makes the spell fizzle
/// (CR 608.2b), so no life is gained.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CARD_IN_A_GRAVEYARD], effects::exile_target_card_and_gain_life::<3>),
    ..oracle::SHADOWFEED
};
