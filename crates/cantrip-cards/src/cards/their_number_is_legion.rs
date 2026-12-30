use cantrip_api::*;
use cantrip_mechanics::{artifacts_you_control, effects, tokens};
use cantrip_oracle as oracle;

/// "Create X tapped 2/2 black Necron Warrior artifact creature tokens, then you gain life equal to the number of artifacts you control.
/// Exile Their Number Is Legion." (CR 111.2, 608.2c): the new Warriors are counted.
fn create_gain_and_exile(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    tokens::create_tapped(g, you, &tokens::NECRON_WARRIOR, item.x)?;
    g.end_sentence();
    g.gain_life(you, artifacts_you_control(g, you) as i32);
    g.end_sentence();
    effects::exile_this(g, item)
}

/// "You may cast this card from your graveyard." is the core's (`Keyword::CastFromYourGraveyard`).
pub static CARD: CardDef = CardDef {
    spell: spell(&[], create_gain_and_exile),
    ..oracle::THEIR_NUMBER_IS_LEGION
};

pub static EXTRA: &[&CardDef] = &[&tokens::NECRON_WARRIOR];
