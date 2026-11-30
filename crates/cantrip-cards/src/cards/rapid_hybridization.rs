use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Destroy target creature. It can't be regenerated. That creature's controller creates a 3/3 green Frog Lizard creature
/// token." (CR 701.8, 701.19c, 608.2h): the token goes to the creature's controller even if it isn't destroyed.
fn rapid_hybridization(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::destroy_no_regen_and_its_controller_creates(g, item, &tokens::FROG_LIZARD)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], rapid_hybridization),
    ..oracle::RAPID_HYBRIDIZATION
};

pub static EXTRA: &[&CardDef] = &[&tokens::FROG_LIZARD];
