use cantrip_api::*;
use cantrip_mechanics::{protection, tokens, triggers};
use cantrip_oracle as oracle;

/// The 2/2 white Knight creature token with protection from red (CR 111.4).
static KNIGHT: CardDef = CardDef {
    statics: &[protection::from::<{ Color::Red as u8 }>("Protection from red")],
    text: "Protection from red",
    ..tokens::KNIGHT_2_2_WHITE
};

pub static EXTRA: &[&CardDef] = &[&KNIGHT, &tokens::GOBLIN];

/// "Put a dream counter on it for each opponent you have. Each opponent creates a 1/1 red Goblin creature token": the
/// opponents still in the game (CR 800.4a), whose Goblins enter together (CR 101.4).
fn dream(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().apnap().filter(|&p| g.state().opponents(item.controller).any(|o| o == p)).collect();
    g.add_counters(item.object, CounterKind::Dream, opponents.len() as i32);
    g.end_sentence();
    let goblin = g.card_id(&tokens::GOBLIN);
    let goblins: Vec<(CardId, PlayerId)> = opponents.into_iter().map(|p| (goblin, p)).collect();
    g.create_tokens_together(&goblins)?;
    Ok(())
}

/// "Add that much {C}": as many as the counters removed, the X announced with the activation (CR 107.3a).
fn add_that_much(g: &mut dyn Game, asker: &Asker, _: Option<Color>) -> Result<(), Suspend> {
    g.add_mana(asker.controller, Mana::C, g.mana_ability_x().unwrap_or(0));
    Ok(())
}

fn create_knight(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &KNIGHT, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            dream,
            "When Rasputin enters, put a dream counter on it for each opponent you have. Each opponent creates a 1/1 red Goblin creature token.",
        ),
        mana_ability(
            TAP.and(remove_one_or_more_counters(CounterKind::Dream)),
            add_by(add_that_much),
            "{T}, Remove one or more dream counters from Rasputin: Add that much {C}.",
        )
        .x_is_mana_amount(),
        ability(
            TAP.and(remove_counters(CounterKind::Dream, 1)),
            create_knight,
            "{T}, Remove a dream counter from Rasputin: Create a 2/2 white Knight creature token with protection from red.",
        ),
    ],
    ..oracle::RASPUTIN_THE_ONEIROMANCER
};
