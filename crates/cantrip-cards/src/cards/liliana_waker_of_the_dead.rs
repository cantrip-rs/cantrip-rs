use cantrip_api::*;
use cantrip_mechanics::{effects, pump, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// +1: "Each player discards a card. Each opponent who can't loses 3 life." (CR 101.4, 701.9): an opponent with no card in hand, or
/// whom this ability can't make discard (CR 101.2). You never lose the life (the ruling).
fn each_player_discards_or_opponents_lose_3(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let losses: Vec<(PlayerId, i32)> = g
        .state()
        .apnap()
        .filter(|&p| p != you && (g.state().zone(Zone::hand(p)).is_empty() || !may_cause(&*g, you, p, CauseKind::Discard)))
        .map(|p| (p, 3))
        .collect();
    effects::each_player_discards_a_card(g, item)?;
    g.end_sentence();
    g.lose_life_together(&losses);
    Ok(())
}

/// −3: "Target creature gets -X/-X until end of turn, where X is the number of cards in your graveyard." (CR 608.2h).
fn minus_your_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let x = g.state().graveyard_cards(item.controller).count() as i32;
    pump(g, item.object, creature, -x, -x);
    Ok(())
}

/// −7: "You get an emblem with ..." (CR 114.2).
fn emblem(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_emblem(g, item.controller, &EMBLEM);
    Ok(())
}

/// "Put target creature card from a graveyard onto the battlefield under your control. It gains haste." (CR 110.2a): with no
/// duration, so for as long as it stays the object it is (the ruling).
fn put_onto_the_battlefield_with_haste(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let creature = g.put_onto_battlefield(card, item.controller, false)?;
    g.end_sentence();
    effects::gain_haste(g, item.object, creature);
    Ok(())
}

pub static EMBLEM: CardDef = CardDef {
    name: "Liliana, Waker of the Dead emblem",
    has_cost: false,
    abilities: &[triggered(
        triggers::BEGINNING_OF_YOUR_COMBAT,
        put_onto_the_battlefield_with_haste,
        "At the beginning of combat on your turn, put target creature card from a graveyard onto the battlefield under your control. It gains haste.",
    )
    .targets(&[targets::CREATURE_CARD_IN_A_GRAVEYARD])],
    text: "At the beginning of combat on your turn, put target creature card from a graveyard onto the battlefield under your control. It gains haste.",
    ..CardDef::BLANK
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), each_player_discards_or_opponents_lose_3, "+1: Each player discards a card. Each opponent who can't loses 3 life."),
        ability(
            loyalty(-3),
            minus_your_graveyard,
            "\u{2212}3: Target creature gets -X/-X until end of turn, where X is the number of cards in your graveyard.",
        )
        .targets(&[targets::CREATURE]),
        ability(
            loyalty(-7),
            emblem,
            "\u{2212}7: You get an emblem with \"At the beginning of combat on your turn, put target creature card from a graveyard onto the battlefield under your control. It gains haste.\"",
        ),
    ],
    ..oracle::LILIANA_WAKER_OF_THE_DEAD
};

pub static EXTRA: &[&CardDef] = &[&EMBLEM];
