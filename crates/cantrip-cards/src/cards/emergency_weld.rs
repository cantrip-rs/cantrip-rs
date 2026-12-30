use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Return target artifact or creature card from your graveyard to your hand. Create a 1/1 colorless Soldier artifact creature
/// token." The card is the one target, so if it is no longer legal the spell does nothing at all (CR 608.2b); while it is, the
/// card goes to your hand and the token is made (CR 111.1).
fn return_then_create_a_soldier_artifact(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_first_target_to_hand(g, item)?;
    g.end_sentence();
    tokens::create_a_soldier_artifact(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT_OR_CREATURE_CARD_IN_YOUR_GRAVEYARD], return_then_create_a_soldier_artifact),
    ..oracle::EMERGENCY_WELD
};

pub static EXTRA: &[&CardDef] = &[&tokens::SOLDIER_ARTIFACT];
