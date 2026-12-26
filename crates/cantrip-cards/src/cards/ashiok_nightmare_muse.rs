use cantrip_api::*;
use cantrip_mechanics::{choose, library, select, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Each opponent exiles the top two cards of their library." (CR 406.2).
fn each_opponent_exiles_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::each_opponent_exiles_top(g, item.controller, 2);
    Ok(())
}

/// The 2/3 blue and black Nightmare creature token (CR 111.4).
pub static NIGHTMARE: CardDef = CardDef {
    // Blue (bit 1) and black (bit 2).
    colors: Some(ColorSet(0b00110)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(3),
    abilities: &[triggered(
        triggers::THIS_ATTACKS_OR_BLOCKS,
        each_opponent_exiles_two,
        "Whenever this token attacks or blocks, each opponent exiles the top two cards of their library.",
    )],
    text: "Whenever this token attacks or blocks, each opponent exiles the top two cards of their library.",
    ..token!(Nightmare)
};

/// "Create a 2/3 blue and black Nightmare creature token with ..." (CR 111.1, 111.2).
fn create_a_nightmare(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &NIGHTMARE, 1)?;
    Ok(())
}

/// "Return target nonland permanent to its owner's hand, then that player exiles a card from their hand." (CR 608.2c, 608.2d): "that
/// player" is the owner, who chooses among all of their hand, the returned card included.
fn return_then_exile_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    let owner = g.obj(permanent).owner;
    g.return_to_hand(&[permanent]);
    // A returned token is in the hand until it ceases to exist, but it is no card (CR 108.2b, 111.6).
    let hand: Vec<ObjectId> = g.state().zone(Zone::hand(owner)).iter().copied().filter(|&card| !g.obj(card).token && !g.obj(card).card_copy).collect();
    let chosen = choose::select(g, owner, item.object, Purpose::Exile, hand, select::cards(select::exactly(1)))?;
    g.exile_all(&chosen);
    Ok(())
}

/// "You may cast up to three spells from among face-up cards your opponents own from exile without paying their mana costs." (CR
/// 118.9, 608.2g, 406.3): while the ability resolves, whoever exiled the cards.
fn cast_their_nightmares(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    let cards: Vec<ObjectId> =
        opponents.iter().flat_map(|&opponent| g.state().zone(Zone::exile(opponent)).iter().copied()).filter(|&card| !g.obj(card).face_down).collect();
    choose::cast_up_to_free(g, item.controller, item.object, &cards, 3)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            loyalty(1),
            create_a_nightmare,
            "+1: Create a 2/3 blue and black Nightmare creature token with \"Whenever this token attacks or blocks, each opponent exiles the top two cards of their library.\"",
        ),
        ability(
            loyalty(-3),
            return_then_exile_a_card,
            "\u{2212}3: Return target nonland permanent to its owner's hand, then that player exiles a card from their hand.",
        )
        .targets(&[targets::NONLAND_PERMANENT]),
        ability(
            loyalty(-7),
            cast_their_nightmares,
            "\u{2212}7: You may cast up to three spells from among face-up cards your opponents own from exile without paying their mana costs.",
        ),
    ],
    ..oracle::ASHIOK_NIGHTMARE_MUSE
};

pub static EXTRA: &[&CardDef] = &[&NIGHTMARE];
