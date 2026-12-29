use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, destroy up to one target nonland permanent. Its controller creates a 3/3 colorless Golem
/// artifact creature token." (CR 701.8, 608.2b, 608.2h): the controller is read as the permanent last was, and gets the token
/// whether or not it was destroyed; with no target, or an illegal one, nobody does (the ruling).
fn destroy_for_a_golem(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::destroy_and_its_controller_creates(g, item, &tokens::GOLEM)
}

/// Vigilance is the core's. "When this creature dies, return target artifact or enchantment card from your graveyard to your
/// hand." (CR 700.4, 115.1)
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            destroy_for_a_golem,
            "When this creature enters, destroy up to one target nonland permanent. Its controller creates a 3/3 colorless Golem artifact creature token.",
        )
        .targets(&[up_to_one(targets::NONLAND_PERMANENT.filter)]),
        triggered(
            triggers::THIS_DIES,
            effects::return_first_target_to_hand,
            "When this creature dies, return target artifact or enchantment card from your graveyard to your hand.",
        )
        .targets(&[targets::ARTIFACT_OR_ENCHANTMENT_CARD_IN_YOUR_GRAVEYARD]),
    ],
    ..oracle::CAVALIER_OF_DAWN
};
pub static EXTRA: &[&CardDef] = &[&tokens::GOLEM];
