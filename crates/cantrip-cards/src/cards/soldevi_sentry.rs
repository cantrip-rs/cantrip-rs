use cantrip_api::*;
use cantrip_mechanics::{effects, regenerate, targets};
use cantrip_oracle as oracle;

const REGENERATE: &str = "Regenerate this creature. When it regenerates this way, that player may draw a card.";

const DRAW: Question = Question::new("Draw", "draw a card?", "", "Draw", "Don't draw");

/// "Choose target opponent. Regenerate this creature." (CR 115.1, 701.19a): the shield keeps the opponent chosen for it, so two
/// shields may be about two of them.
fn regenerate_this_about_the_opponent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(opponent) = g.state().target(item, 0).player() {
        regenerate::with_more(g, item, item.object, u32::from(opponent.0));
    }
    Ok(())
}

fn when_it_regenerates(g: &mut dyn Game, asker: &Asker, _: ObjectId, _: &[Replaced]) -> Vec<Together> {
    let opponent = PlayerId(g.replacement_value() as u8);
    regenerate::when_it_regenerates_this_way(g, asker, &CARD, Target::Player(opponent))
}

/// "That player may draw a card" (CR 608.2d): the choice is theirs, and not offered while they can't draw (CR 121.3).
fn that_player_may_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = item.subject.player() {
        effects::may_draw(g, player, item.object, 1, &DRAW)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}"),
        regenerate_this_about_the_opponent,
        "{1}: Choose target opponent. Regenerate this creature. When it regenerates this way, that player may draw a card.",
    )
    .targets(&[targets::OPPONENT])],
    granted_replacements: &[regenerate::shield_with_more(when_it_regenerates, REGENERATE)],
    delayed: &[delayed_trigger(that_player_may_draw, "When it regenerates this way, that player may draw a card.")],
    ..oracle::SOLDEVI_SENTRY
};
