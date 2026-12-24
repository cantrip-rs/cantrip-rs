use cantrip_api::*;
use cantrip_mechanics::{casualty, copy, targets};
use cantrip_oracle as oracle;

/// "Exile target instant or sorcery card from an opponent's graveyard. Copy that card. You may cast the copy without paying its
/// mana cost." Casualty 3 copies the spell, and the copy may choose a new target (CR 702.153a, 707.10). The exile, copy and free cast
/// are `copy::exile_first_target_and_may_cast_a_copy_without_paying`, as Reenact the Crime does.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::INSTANT_OR_SORCERY_CARD_IN_AN_OPPONENTS_GRAVEYARD], copy::exile_first_target_and_may_cast_a_copy_without_paying),
    optional_cost: Some(casualty::optional::<3>()),
    labels: &["Cast without casualty", "Casualty 3: sacrifice a creature with power 3 or greater"],
    abilities: &[casualty::trigger("Casualty 3 (As you cast this spell, you may sacrifice a creature with power 3 or greater. When you do, copy this spell and you may choose a new target for the copy.)")],
    ..oracle::FLAWLESS_FORGERY
};
