use cantrip_api::*;
use cantrip_mechanics::{history, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever you draw your second card each turn, create a 2/2 blue Drake creature token with flying." (CR 111.1, 121.2).
fn create_a_drake(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::DRAKE, 1)?;
    Ok(())
}

/// "Whenever you draw your fifth card each turn" (CR 121.2, 603.2): the draw with four cards drawn by the controller earlier this turn.
fn you_draw_your_fifth_card(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Drew { player, .. } if *player == me.controller && history::drawn_this_turn(q, *player) == 4 => Fired::PLAIN,
        _ => None,
    }
}

/// "Alandra and Drakes you control each get +X/+X until end of turn, where X is the number of cards in your hand" (CR 611.2a, 608.2h):
/// X is counted once, as the ability resolves, and the Drakes are those you control then. Alandra's own pump is on the ability's source.
fn alandra_and_drakes_get_plus_x_for_cards_in_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = cantrip_mechanics::cards_in_hand(g, item.controller) as i32;
    let drake = g.words(item.object).subtype(Subtype::Drake);
    let drakes: Vec<ObjectId> =
        g.permanents_of(item.controller).into_iter().filter(|&id| id != item.object && g.chars(id).has_subtype(drake)).collect();
    // The pumps are one instruction (`Game::one_instruction`): the state triggers judge the group pumped, not part-way.
    g.one_instruction(&mut |g| {
        cantrip_mechanics::pump(g, item.object, item.object, x, x);
        for &drake in &drakes {
            cantrip_mechanics::pump(g, item.object, drake, x, x);
        }
        Ok(())
    })
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOU_DRAW_YOUR_SECOND_CARD,
            create_a_drake,
            "Whenever you draw your second card each turn, create a 2/2 blue Drake creature token with flying.",
        ),
        triggered(
            when_asked(EventMask::DREW, you_draw_your_fifth_card),
            alandra_and_drakes_get_plus_x_for_cards_in_hand,
            "Whenever you draw your fifth card each turn, Alandra and Drakes you control each get +X/+X until end of turn, where X is the number of cards in your hand.",
        ),
    ],
    ..oracle::ALANDRA_SKY_DREAMER
};

pub static EXTRA: &[&CardDef] = &[&tokens::DRAKE];
