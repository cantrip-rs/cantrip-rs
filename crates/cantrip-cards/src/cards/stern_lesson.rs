use cantrip_api::*;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// "Draw two cards, then discard a card. Create a tapped Powerstone token." (CR 121.1, CR 701.9, CR 111.10h) The draw and the
/// discard are done before the Powerstone is made, and the Powerstone is made tapped.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw_then_discard::<2, 1>(g, item)?;
    g.end_sentence();
    tokens::create_tapped_powerstone(g, item.controller)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::STERN_LESSON };

pub static EXTRA: &[&CardDef] = &[&tokens::POWERSTONE];
