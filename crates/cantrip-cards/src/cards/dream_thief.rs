use cantrip_api::*;
use cantrip_mechanics::{history, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Draw a card if you've cast another blue spell this turn" (CR 121.1, 608.2h): a spell cast this turn other than the Thief's
/// own cast (the Thief is blue too), counted as the ability resolves; its colour is as it was cast.
fn draw_if_you_cast_another_blue_spell_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let blue = g.words(item.object).color(Color::Blue);
    let own = history::cast_of(g, item.object).map(|cast| cast.spell);
    let q: &dyn Query = &*g;
    let cast_another = q.history().casts_by(item.controller).any(|cast| Some(cast.spell) != own && cast.chars(q).colors.has(blue));
    if cast_another {
        g.draw(item.controller, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        draw_if_you_cast_another_blue_spell_this_turn,
        "When this creature enters, draw a card if you've cast another blue spell this turn.",
    )],
    ..oracle::DREAM_THIEF
};
