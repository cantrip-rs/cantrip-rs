use cantrip_api::*;
use cantrip_mechanics::{effects, history, library, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

use super::undercity::CARD as UNDERCITY;

/// "Add {C}. If you have the initiative, add {C}{C} instead." (CR 605.1a, 614.1a), read as the mana ability resolves.
fn add_colorless(g: &mut dyn Game, asker: &Asker, _: Option<Color>) -> Result<(), Suspend> {
    let amount = if g.state().player(asker.controller).initiative { 2 } else { 1 };
    g.add_mana(asker.controller, Mana::C, amount);
    Ok(())
}

/// "Exile cards from the top of your library until you exile a nonland card. You may cast that card without paying its mana cost."
/// (CR 608.2g, 118.9): cast now or not at all, and every card not cast stays exiled.
fn exile_until_a_nonland_card_and_may_cast_it_free(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (_, nonland) = library::exile_until_nonland(g, item.controller, None, &|_, _| true);
    if let Some(card) = nonland {
        effects::may_cast_without_paying(g, item.controller, card)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::take_the_initiative, "When this artifact enters, you take the initiative."),
        mana_ability(TAP, add(Mana::C).by(add_colorless), "{T}: Add {C}. If you have the initiative, add {C}{C} instead."),
        ability(
            cost("{3}, {T}"),
            exile_until_a_nonland_card_and_may_cast_it_free,
            "{3}, {T}: Exile cards from the top of your library until you exile a nonland card. You may cast that card without paying its mana cost. Activate only if you've completed a dungeon.",
        )
        .condition(|q, asker| history::completed_a_dungeon(q, asker.controller)),
    ],
    ..oracle::SAREVOKS_TOME
};

pub static EXTRA: &[&CardDef] = &[&UNDERCITY];
