use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// A life total as `ChosenValue::Number` keeps it, and back: the bits of the number, as a total can be below 0 (Platinum Angel).
fn noted(life: i32) -> ChosenValue {
    ChosenValue::Number(life as u32)
}

/// "As this enchantment enters, note your life total." (CR 614.1c, 607.2d): the player it enters under the control of.
fn enters_noting_your_life_total(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    entering.chosen_number = Some(g.state().player(entering.controller).life as u32);
    Ok(())
}

/// "Draw a card if your life total is greater than or equal to the last noted life total for this enchantment. Then note your life
/// total." (CR 608.2c, 607.2d): the "if" is part of the effect and no condition of the trigger (CR 603.4), so the total is compared once,
/// as the ability resolves, and is noted whether or not a card was drawn. The note is the enchantment's, so a new controller compares
/// with the last one's. Where none was noted there is nothing to compare with and no card is drawn.
fn draw_if_not_below_the_noted_total_then_note(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let last = {
        let q: &dyn Query = g;
        q.state().chosen_number(q.linked(item)).map(|bits| bits as i32)
    };
    if last.is_some_and(|last| g.state().player(item.controller).life >= last) {
        effects::draw(g, item, 1)?;
    }
    let by = {
        let q: &dyn Query = g;
        q.linked(item)
    };
    let now = noted(g.state().player(item.controller).life);
    g.remember_chosen(by, now);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(enters_noting_your_life_total),
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            draw_if_not_below_the_noted_total_then_note,
            "At the beginning of your upkeep, draw a card if your life total is greater than or equal to the last noted life total for this enchantment. Then note your life total.",
        ),
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_spell_of_color::<{ Color::White as u8 }>),
            effects::gain_one_life,
            "Whenever you cast a white spell, you gain 1 life.",
        ),
    ],
    ..oracle::SIGARDAS_SPLENDOR
};
