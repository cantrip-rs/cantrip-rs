use cantrip_api::*;
use cantrip_mechanics::{effects, lands_you_control, library};
use cantrip_oracle as oracle;

const REVEAL: Question = Question::new(
    "Reveal",
    "reveal the top card of your library?",
    "A basic land card is put onto the battlefield tapped; any other card stays on top",
    "Reveal it",
    "Don't reveal it",
);

/// "Activate only if an opponent controls at least two more lands than you" (CR 602.5b, 109.4): one opponent alone has them, so two
/// opponents with one more land each are not enough.
fn an_opponent_controls_two_more_lands(q: &dyn Query, asker: &Asker) -> bool {
    let ours = lands_you_control(q, asker.controller);
    q.state().opponents(asker.controller).any(|opponent| lands_you_control(q, opponent) >= ours + 2)
}

/// "Scry 1, then you may reveal the top card of your library. If a basic land card is revealed this way, put it onto the battlefield
/// tapped." (CR 701.22a, 701.20a, 205.4a): any other card stays on top.
fn scry_then_may_reveal_a_basic_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::scry_one(g, item)?;
    g.end_sentence();
    let Some(top) = library::may_reveal_top_card(g, item, &REVEAL)? else { return Ok(()) };
    let chars = g.chars(top);
    if chars.is(CardType::Land) && chars.supertypes.basic {
        g.put_onto_battlefield(top, item.controller, true)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(
            cost("{2}, {T}"),
            scry_then_may_reveal_a_basic_land,
            "{2}, {T}: Scry 1, then you may reveal the top card of your library. If a basic land card is revealed this way, put it onto the battlefield tapped. Activate only if an opponent controls at least two more lands than you.",
        )
        .condition(an_opponent_controls_two_more_lands),
    ],
    ..oracle::ISOLATED_WATCHTOWER
};
