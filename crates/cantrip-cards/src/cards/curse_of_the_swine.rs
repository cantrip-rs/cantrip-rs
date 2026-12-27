use cantrip_api::*;
use cantrip_mechanics::{targets, tokens};
use cantrip_oracle as oracle;

/// "Exile X target creatures. For each creature exiled this way, its controller creates a 2/2 green Boar creature token."
/// (CR 107.3, 601.2c)
fn swine(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::exile_targets_each_controller_creates(g, item, &tokens::BOAR)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE.counted()], swine), ..oracle::CURSE_OF_THE_SWINE };

pub static EXTRA: &[&CardDef] = &[&tokens::BOAR];
