use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// How many of the colors chosen for `by` the spell is (CR 105.2, 607.2d): 0, 1 or 2. The spell is read as it is on the stack, or as it
/// last was there (CR 608.2h).
fn chosen_colors_it_is(q: &dyn Query, by: Linked, spell: Target) -> u32 {
    match (q.state().chosen_colors(by), spell) {
        (Some(chosen), Target::Object(spell)) => q.chars(spell).colors.iter().filter(|&color| chosen.has(color)).count() as u32,
        _ => 0,
    }
}

/// "Whenever you cast a spell, if it's at least one of the chosen colors" (CR 603.4), about that spell.
fn you_cast_a_spell_of_a_chosen_color(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::you_cast_a_spell_about_it(q, me, event).filter(|fired| chosen_colors_it_is(q, q.linked_to(me), fired.subject) > 0)
}

/// "You gain 1 life for each of the chosen colors it is": counted as this resolves (CR 608.2h). A spell that is none of them any more
/// gains nothing, which is the intervening "if" asked again (CR 603.4).
fn gain_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let life = chosen_colors_it_is(g, g.linked(item), item.subject);
    g.gain_life(item.controller, life as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_choosing_two_colors),
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, you_cast_a_spell_of_a_chosen_color),
        gain_life,
        "Whenever you cast a spell, if it's at least one of the chosen colors, you gain 1 life for each of the chosen colors it is.",
    )],
    ..oracle::TABLET_OF_THE_GUILDS
};
