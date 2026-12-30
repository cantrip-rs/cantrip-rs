use cantrip_api::*;
use cantrip_mechanics::{effects, hand};
use cantrip_oracle as oracle;

/// "Draw two cards. You may put a land card from your hand onto the battlefield." (CR 121.1, 608.2d): the controller draws two,
/// then may put one land card from their hand onto the battlefield, untapped, which is not playing a land (CR 305.4).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 2)?;
    g.end_sentence();
    hand::may_put_onto_battlefield(g, item.controller, item.object, |c| c.is(CardType::Land))?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::EUREKA_MOMENT };
