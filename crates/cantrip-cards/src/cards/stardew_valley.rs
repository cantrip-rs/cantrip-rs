use cantrip_api::*;
use cantrip_mechanics::{choose, effects, targets, tokens, TAP_AN_UNTAPPED_CREATURE};
use cantrip_oracle as oracle;

pub static EXTRA: &[&CardDef] = &[&tokens::FOOD];

/// "Draw a card, then another player of your choice may gain control of that permanent" (CR 608.2c, 608.2d, 611.2a): you choose the
/// player once you have drawn, and that player decides. With the target illegal nothing happens, the draw included (CR 608.2b).
fn draw_then_another_player_may_gain_control_of_that_permanent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    static QUESTION: Question = Question::new("Control", "gain control of that permanent?", "", "Gain control", "Decline");
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    g.draw(item.controller, 1);
    g.end_sentence();
    let others: Vec<PlayerId> = g.state().apnap().filter(|&p| p != item.controller).collect();
    let Some(chosen) = choose::player_about(g, item.controller, item.object, others, "GainControlOf", permanent)? else { return Ok(()) };
    if effects::ask_may(g, chosen, item.object, Purpose::Ask(&QUESTION))? {
        g.gain_control(item.object, permanent, chosen, Duration::Indefinite);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(cost("{2}").and(TAP).and(TAP_AN_UNTAPPED_CREATURE), tokens::create_a_food_token, "{2}, {T}, Tap an untapped creature you control: Create a Food token."),
        ability(
            cost("{3}").and(TAP),
            draw_then_another_player_may_gain_control_of_that_permanent,
            "{3}, {T}: Choose target permanent you control. Draw a card, then another player of your choice may gain control of that permanent. Activate only as a sorcery.",
        )
        .targets(&[targets::PERMANENT_YOU_CONTROL])
        .sorcery_speed(),
    ],
    ..oracle::STARDEW_VALLEY
};
