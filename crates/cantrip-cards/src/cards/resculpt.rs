use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Exile target artifact or creature. Its controller creates a 4/4 blue and red Elemental creature token." (CR 701.13a, 111.2).
fn resculpt(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::exile_and_its_controller_creates(g, item, &tokens::ELEMENTAL_4_4_BLUE_RED)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::ARTIFACT_OR_CREATURE], resculpt), ..oracle::RESCULPT };

pub static EXTRA: &[&CardDef] = &[&tokens::ELEMENTAL_4_4_BLUE_RED];
