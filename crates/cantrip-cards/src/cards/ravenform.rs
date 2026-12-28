use cantrip_api::*;
use cantrip_mechanics::{effects, foretell, targets, tokens};
use cantrip_oracle as oracle;

/// "Exile target artifact or creature. Its controller creates a 1/1 blue Bird creature token with flying." (CR 701.13a, 111.2): its
/// controller is the one it had as it was exiled (CR 608.2h). If the target is no longer legal, nothing happens (CR 608.2b).
fn exile_and_its_controller_gets_a_bird(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::exile_and_its_controller_creates(g, item, &tokens::BLUE_BIRD_1_1)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT_OR_CREATURE], exile_and_its_controller_gets_a_bird),
    abilities: &[foretell::ABILITY],
    foretell: Some(mana("{U}")),
    ..oracle::RAVENFORM
};

pub static EXTRA: &[&CardDef] = &[&tokens::BLUE_BIRD_1_1];
