use cantrip_api::*;
use cantrip_mechanics::{effects, statics, triggers};
use cantrip_oracle as oracle;

const MAY_DRAW: Question = Question::new("Draw", "draw a card and lose 1 life?", "", "Draw", "Don't draw");

/// "Put a +1/+1 counter on Taborax. If that creature was a Cleric, you may draw a card. If you do, you lose 1 life." (CR 122.1,
/// 608.2h, 118.12): the counter goes on only while Taborax is still there, the rest happens all the same (the 2020-09-25 ruling).
/// The creature is judged as it last was, the subtype a word of this text (CR 612.2), and "if you do" is whether you chose to draw.
fn counter_and_maybe_draw_for_a_cleric(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::plus_one_counter_on_this(g, item)?;
    g.end_sentence();
    let cleric = g.words(item.object).subtype(Subtype::Cleric);
    let was_a_cleric = matches!(item.subject, Target::Object(dead) if g.chars(dead).has_subtype(cleric));
    if was_a_cleric && effects::may_draw(g, item.controller, item.object, 1, &MAY_DRAW)? {
        g.end_sentence();
        g.lose_life(item.controller, 1);
    }
    Ok(())
}

/// Flying is a core keyword.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ANOTHER_NONTOKEN_CREATURE_YOU_CONTROL_DIES_ABOUT_IT,
        counter_and_maybe_draw_for_a_cleric,
        "Whenever another nontoken creature you control dies, put a +1/+1 counter on Taborax. If that creature was a Cleric, you may draw a card. If you do, you lose 1 life.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        statics::itself_with_plus_one_counters::<5>,
        statics::have_lifelink,
        "Taborax has lifelink as long as it has five or more +1/+1 counters on it.",
    )],
    ..oracle::TABORAX_HOPES_DEMISE
};
