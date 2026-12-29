use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Draw cards equal to the number of cards in your library, then put a card from your hand on top of your library. You have
/// no maximum hand size until your next turn." (CR 121.1, 608.2c, 608.2h, 514.2): the library is counted as the spell
/// resolves, and drawing all of it is no draw from an empty library (CR 704.5b). The effect lasts until that player's next
/// turn begins, so this turn's cleanup asks no discard and the next turn's does (the ruling).
fn enter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let size = g.state().zone(Zone::library(you)).len() as u32;
    g.draw(you, size);
    g.end_sentence();
    effects::put_cards_from_hand_on_top(g, you, item.object, 1)?;
    g.end_sentence();
    g.add_effect(item.object, item.object, EffectKind::MaximumHandSize(None), Duration::UntilNextTurnOf(you));
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], enter), ..oracle::ENTER_THE_INFINITE };
