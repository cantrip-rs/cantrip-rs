use cantrip_api::*;
use cantrip_mechanics::effects::ask_may;
use cantrip_mechanics::history::done_this_turn;
use cantrip_mechanics::{choose_color_for, permanents_with_subtype_you_control, targets, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "Carpet of Flowers",
    "add one mana of any one color for each Island that opponent controls?",
    "You may do this only until you have added mana with this ability this turn",
    "Add mana",
    "Don't add",
);

/// "If you haven't added mana with this ability this turn" (CR 603.4): the intervening "if", asked as a main phase begins and
/// again as the ability resolves.
fn not_added_this_turn(q: &dyn Query, asker: &Asker) -> bool {
    !done_this_turn(q, asker)
}

/// "You may add X mana of any one color, where X is the number of Islands target opponent controls." (CR 608.2d, 608.2h): not
/// a mana ability (the ruling), X counted as it resolves, and the color chosen then. With X 0 no mana could be added, so there
/// is nothing to ask and the ability counts as not having added mana.
fn add_mana_for_islands(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let island = g.words(item.object).subtype(Subtype::Island);
    let x = permanents_with_subtype_you_control(g, opponent, island) as u32;
    if x == 0 || !ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        return Ok(());
    }
    let color = choose_color_for(g, item.controller, item.object, ColorUse::AddMana)?;
    g.note_done(item);
    g.add_mana(item.controller, color.mana(), x);
    Ok(())
}

/// "At the beginning of each of your main phases, if you haven't added mana with this ability this turn, ..." (CR 505.1, 603.2).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::STEP_BEGAN, triggers::each_of_your_main_phases),
        add_mana_for_islands,
        "At the beginning of each of your main phases, if you haven't added mana with this ability this turn, you may add X mana of any one color, where X is the number of Islands target opponent controls.",
    )
    .condition(not_added_this_turn)
    .targets(&[targets::OPPONENT])],
    ..oracle::CARPET_OF_FLOWERS
};
