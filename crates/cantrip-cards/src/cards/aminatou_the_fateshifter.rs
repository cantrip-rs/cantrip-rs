use cantrip_api::*;
use cantrip_mechanics::{effects, exile_and_return_under, targets};
use cantrip_oracle as oracle;

const DIRECTION: Question = Question::new(
    "ChooseLeftOrRight",
    "choose left?",
    "Each player gains control of the nonland permanents of the next player in the chosen direction",
    "Left",
    "Right",
)
.no_default();

/// "Draw a card, then put a card from your hand on top of your library." (CR 608.2c).
fn draw_then_put_back(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.draw(item.controller, 1);
    effects::put_cards_from_hand_on_top(g, item.controller, item.object, 1)
}

/// "Another target permanent you own" (CR 115.1, 108.3): any permanent with you as its owner, whoever controls it, but Aminatou.
fn another_permanent_you_own(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if id != asker.source && q.is_on_battlefield(id) && q.obj(id).owner == asker.controller)
}

/// "Exile another target permanent you own, then return it to the battlefield under your control." (CR 400.7): a new
/// object. A token ceases to exist in exile and doesn't return (CR 111.7).
fn blink(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    exile_and_return_under(g, permanent, item.controller)
}

/// "Choose left or right. Each player gains control of all nonland permanents other than Aminatou controlled by the next player in
/// the chosen direction." (CR 101.4, 611.2a, 613.1b): the player to the left is the next in turn order. What each player controls
/// is read before anything changes hands, all of it does at once, and it lasts indefinitely (the rulings).
fn shift_fates(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let left = effects::ask_may(g, item.controller, item.object, Purpose::Ask(&DIRECTION))?;
    let players: Vec<PlayerId> = g.state().apnap().collect();
    let mut gains: Vec<(ObjectId, PlayerId)> = Vec::new();
    for &player in &players {
        let next = g.state().next_player(player);
        let (from, to) = if left { (next, player) } else { (player, next) };
        if from != to {
            gains.extend(g.permanents_of(from).into_iter().filter(|&id| id != item.object && !g.chars(id).is(CardType::Land)).map(|id| (id, to)));
        }
    }
    g.one_instruction(&mut |g| {
        g.settle_once(&mut |g| {
            for &(permanent, player) in &gains {
                g.gain_control(item.object, permanent, player, Duration::Indefinite);
            }
        });
        Ok(())
    })
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), draw_then_put_back, "+1: Draw a card, then put a card from your hand on top of your library."),
        ability(loyalty(-1), blink, "\u{2212}1: Exile another target permanent you own, then return it to the battlefield under your control.")
            .targets(&[target(another_permanent_you_own)]),
        ability(
            loyalty(-6),
            shift_fates,
            "\u{2212}6: Choose left or right. Each player gains control of all nonland permanents other than Aminatou controlled by the next player in the chosen direction.",
        ),
    ],
    ..oracle::AMINATOU_THE_FATESHIFTER
};
