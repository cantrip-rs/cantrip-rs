use cantrip_api::*;
use cantrip_mechanics::replacements::{instead_of_drawing, you_would_draw_a_card};
use cantrip_mechanics::{effects, top_of_library};
use cantrip_oracle as oracle;

/// "Exile the top card of your library face down instead" (CR 614.1a, 406.3, 607.2a): the card is exiled with this creature and
/// no player may look at it. With an empty library the draw is still replaced, by nothing, so that player drew from no empty library
/// (the ruling, CR 704.5b).
fn exile_the_top_card(g: &mut dyn Game, asker: &Asker, _: &[Replaced]) -> Vec<Together> {
    let top = top_of_library(g, asker.controller, 1);
    let by = g.linked_to(asker);
    g.exile_face_down(&top, Some(by));
    Vec::new()
}

/// "Return all cards exiled with Asmodeus to their owner's hand and you lose that much life" (CR 607.2a): as much life as cards
/// returned, wherever a replacement sent them - a commander to the command zone (CR 903.9b; `effects::moved_this_way`). An Asmodeus that left and
/// came back is a new object, with none of the earlier cards (CR 400.7).
fn return_all_and_lose_that_much_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let exiled = g.exiled_with(g.linked(item));
    let returned = effects::moved_this_way(g, &exiled, |g| {
        g.return_to_hand(&exiled);
    });
    g.lose_life(item.controller, returned.len() as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::Draw,
        you_would_draw_a_card,
        instead_of_drawing,
        "exiles the top card of your library face down instead",
    )
    .then(exile_the_top_card)],
    abilities: &[
        ability(cost("{B}{B}{B}"), |g, item| effects::draw(g, item, 7), "{B}{B}{B}: Draw seven cards."),
        ability(
            cost("{B}"),
            return_all_and_lose_that_much_life,
            "{B}: Return all cards exiled with Asmodeus to their owner's hand and you lose that much life.",
        ),
    ],
    ..oracle::ASMODEUS_THE_ARCHFIEND
};
