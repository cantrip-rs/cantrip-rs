use cantrip_api::*;
use cantrip_mechanics::library::{self, Rest};
use cantrip_mechanics::select;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "If an opponent cast a blue and/or black spell this turn" (CR 603.4): an intervening if. It is checked when the ability
/// triggers and again as it resolves. The spell was cast by an opponent of this creature's controller, this turn.
fn an_opponent_cast_a_blue_or_black_spell_this_turn(q: &dyn Query, asker: &Asker) -> bool {
    let blue = q.words(asker.source).color(Color::Blue);
    let black = q.words(asker.source).color(Color::Black);
    q.state().opponents_ever(asker.controller).any(|opponent| {
        q.history().casts_by(opponent).any(|cast| {
            let colors = cast.chars(q).colors;
            colors.has(blue) || colors.has(black)
        })
    })
}

const PERMANENT_CARD: Selection = Selection::of(select::up_to(1), &[select::PERMANENT_CARD]).called("permanent card");

/// "Look at the top four cards of your library. You may reveal a permanent card from among them and put it into your hand. Put
/// the rest on the bottom of your library in a random order." (CR 401.4, 701.20, 110.4a).
fn look_for_a_permanent_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::look_at_top_select(g, item.controller, item.object, 4, PERMANENT_CARD, true, Rest::BottomRandom)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        look_for_a_permanent_card,
        "When this creature enters, if an opponent cast a blue and/or black spell this turn, look at the top four cards of your library. You may reveal a permanent card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.",
    )
    .condition(an_opponent_cast_a_blue_or_black_spell_this_turn)],
    ..oracle::SANDSTALKER_MOLOCH
};
