use cantrip_api::*;
use cantrip_mechanics::library::{self, Rest};
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "Look at the top X cards of your library, where X is the number of Forests you control. You may reveal a creature card from
/// among them and put it into your hand. Put the rest on the bottom of your library in any order." (CR 401.4, 107.3). X is
/// counted as the ability resolves; "Forests" is a word of this card's text, and a permanent is a Forest when the layers make it so (CR 613.1).
fn look_for_a_creature_at_forest_count(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let forest = g.words(item.object).subtype(Subtype::Forest);
    let forests = g.permanents_of(item.controller).into_iter().filter(|&permanent| g.chars(permanent).subtypes.has(forest)).count();
    library::look_at_top(g, item.controller, item.object, forests, (0, 1), true, |c| c.is(CardType::Creature), Rest::BottomChosen)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        look_for_a_creature_at_forest_count,
        "When this creature enters, look at the top X cards of your library, where X is the number of Forests you control. You may reveal a creature card from among them and put it into your hand. Put the rest on the bottom of your library in any order.",
    )],
    ..oracle::NESSIAN_GAME_WARDEN
};
