use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Any player may activate this ability but only as a sorcery." (CR 602.2, 602.5d): the player activating it needs priority in a main
/// phase of their own turn with the stack empty, whoever controls the enchantment.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{4}"),
        effects::return_first_target_to_hand,
        "{4}: Return target creature card from a graveyard to its owner's hand. Any player may activate this ability but only as a sorcery.",
    )
    .targets(&[targets::CREATURE_CARD_IN_A_GRAVEYARD])
    .sorcery_speed()
    .any_player_may_activate()],
    ..oracle::ENDBRINGERS_REVEL
};
