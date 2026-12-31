use cantrip_api::*;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// "You draw two cards, lose 2 life, then create a Blood token." Each step happens in order (CR 121.1, CR 119.3, CR 111.10g).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 2)?;
    g.lose_life(item.controller, 2);
    g.end_sentence();
    tokens::create_blood(g, item.controller)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::POINTED_DISCUSSION };

pub static EXTRA: &[&CardDef] = &[&tokens::BLOOD];
