use cantrip_api::*;
use cantrip_mechanics::{choose, effects, goad, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "GiveControl",
    "have an opponent gain control of {source}?",
    "It is goaded for as long as they control it",
    "Give it away",
    "Keep it",
);

/// "You may have an opponent gain control of it. If you do, it's goaded for as long as they control it" (CR 608.2d, 118.12,
/// 701.15a-b): the opponent is no target, chosen as the ability resolves; the control lasts for good (CR 611.2a). This ability's
/// controller goads it, whoever controls it, until that opponent no longer does.
fn deal_with_the_black_guardian(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (you, vislor) = (item.controller, item.object);
    if !effects::ask_may_this_card(g, item, Purpose::Ask(&ASK))? {
        return Ok(());
    }
    let opponents = g.state().opponents(you).collect();
    let Some(opponent) = choose::player_about(g, you, vislor, opponents, "GainControlOf", vislor)? else { return Ok(()) };
    g.gain_control(vislor, vislor, opponent, Duration::Indefinite);
    g.end_sentence();
    let while_they_control_it = Duration::AsLongAs(g.card_id(&CARD), opponent.0);
    goad::goad_for(g, item, vislor, while_they_control_it);
    Ok(())
}

/// "For as long as they control it" (CR 611.2b): the player whose seat is the number of the effect's duration controls the goaded
/// creature. It ends for good the first time they don't.
const WHILE_THEY_CONTROL_IT: Lasting = Lasting {
    text: "that player controls it",
    holds: |q, effect| matches!(effect.duration, Duration::AsLongAs(_, seat) if q.controller(effect.affected) == PlayerId(seat)),
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            deal_with_the_black_guardian,
            "Deal with the Black Guardian \u{2014} When Vislor Turlough enters, you may have an opponent gain control of it. If you do, it's goaded for as long as they control it.",
        ),
        triggered(
            triggers::YOUR_END_STEP,
            effects::draw_a_card_then_lose_life_equal_to_cards_in_hand,
            "At the beginning of your end step, draw a card, then you lose life equal to the number of cards in your hand.",
        ),
    ],
    lasting: &[WHILE_THEY_CONTROL_IT; MAX_SEATS],
    ..oracle::VISLOR_TURLOUGH
};
