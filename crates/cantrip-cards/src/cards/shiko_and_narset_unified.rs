use cantrip_api::*;
use cantrip_mechanics::{effects, flurry, targets};
use cantrip_oracle as oracle;

/// "If it targets a permanent or player" (CR 115.1, 110.1), read as the ability resolves (CR 608.2c): the spell's targets as they are by
/// then, changed ones included, or as they last were if it has left the stack (CR 608.2h). A card in a graveyard, a spell or an
/// ability on the stack are no permanents, and a target that has left the battlefield, or the game, is ignored (CR 115.9b).
fn targets_a_permanent_or_player(q: &dyn Query, spell: ObjectId) -> bool {
    targets::spell_or_last_known(q, spell).is_some_and(|item| {
        q.state().targets(item).iter().any(|target| match *target {
            Target::Player(player) => q.state().in_game(player),
            Target::Object(id) => targets::permanent(q, id),
            _ => false,
        })
    })
}

/// "Copy that spell if it targets a permanent or player, and you may choose new targets for the copy. If you don't copy a spell this
/// way, draw a card" (CR 707.10, 707.10c, 121.1): the spell the flurry trigger is about is copied, with a choice of new targets, when it
/// targets such a thing. The draw asks whether a copy was made, so a spell that can't be copied (See Double, CR 101.2) draws a card.
fn copy_it_or_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = item.subject.object() else { return Ok(()) };
    if targets_a_permanent_or_player(g, spell) && g.copy_spell(spell, item.controller, true)?.is_some() {
        return Ok(());
    }
    effects::draw_a_card(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[flurry::trigger(
        "Whenever you cast your second spell each turn, copy that spell if it targets a permanent or player, and you may choose new targets for the copy. If you don't copy a spell this way, draw a card.",
        copy_it_or_draw,
    )],
    ..oracle::SHIKO_AND_NARSET_UNIFIED
};
