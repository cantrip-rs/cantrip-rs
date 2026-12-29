use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_mechanics::tokens::SHAPESHIFTER;
use cantrip_oracle as oracle;

/// "Exile target creature. Its controller creates a 1/1 colorless Shapeshifter creature token with changeling": the controller
/// it had on the battlefield (CR 608.2h), who makes the token even though the creature is gone. A target that has become illegal
/// leaves the spell not resolving, so no token (ruling).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::exile_and_its_controller_creates(g, item, &SHAPESHIFTER)
}

pub static EXTRA: &[&CardDef] = &[&SHAPESHIFTER];

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effect), ..oracle::CRIB_SWAP };
