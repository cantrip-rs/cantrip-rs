use cantrip_api::*;
use cantrip_mechanics::{choose, effects, library, targets, tokens};

// The Dungeon of the Mad Mage dungeon (CR 309): nine rooms, the arrows between them, and each room's ability, which triggers as a
// venture marker moves into it (CR 309.4c). `Game::venture_into_the_dungeon` offers it and walks the marker (CR 701.49).

/// Room 3, Twisted Caverns (CR 508.1c, 611.2a): "your next turn" is the next one of the ability's controller.
fn twisted_caverns(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = targets::object(g, item, 0) {
        g.add_effect(item.object, creature, EffectKind::CantAttack, Duration::UntilNextTurnOf(item.controller));
    }
    Ok(())
}

/// Room 5, Runestone Caverns: lands are played and spells cast, for their costs and at their usual times (CR 305.1, 601.3), for as
/// long as the cards stay in exile, as no time is named.
fn runestone_caverns(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    library::exile_top_may_play(g, you, 2, you, PlayGrant { lands: true, ..PlayGrant::CAST });
    Ok(())
}

/// A 1/1 black Skeleton creature token.
pub static SKELETON: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Black)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    ..token!(Skeleton)
};

/// Room 6, Muiral's Graveyard.
fn muirals_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &SKELETON, 2)?;
    Ok(())
}

/// Room 8, Mad Wizard's Lair (CR 121.6c, 608.2g, 118.9): the cards this drew, still in hand, one of which may be cast as the ability
/// resolves. A land is no spell.
fn mad_wizards_lair(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let drawn = g.draw_with_receipt(you, 3);
    g.reveal(you, &drawn);
    g.end_sentence();
    choose::cast_up_to_free(g, you, item.object, &drawn, 1)
}

/// "Scry N" (CR 701.22a).
fn scry<const N: usize>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::scry(g, item, N)
}

pub static CARD: CardDef = CardDef {
    name: "Dungeon of the Mad Mage",
    types: TypeSet::of(&[CardType::Dungeon]),
    has_cost: false,
    dungeon: &[&[1], &[2, 3], &[4], &[4], &[5, 6], &[7], &[7], &[8], &[]],
    abilities: &[
        delayed_trigger(effects::gain_one_life, "You gain 1 life."),
        delayed_trigger(scry::<1>, "Scry 1."),
        delayed_trigger(tokens::create_a_treasure, "Create a Treasure token."),
        delayed_trigger(twisted_caverns, "Target creature can't attack until your next turn.").targets(&[targets::CREATURE]),
        delayed_trigger(scry::<2>, "Scry 2."),
        delayed_trigger(runestone_caverns, "Exile the top two cards of your library. You may play them."),
        delayed_trigger(muirals_graveyard, "Create two 1/1 black Skeleton creature tokens."),
        delayed_trigger(scry::<3>, "Scry 3."),
        delayed_trigger(mad_wizards_lair, "Draw three cards and reveal them. You may cast one of them without paying its mana cost."),
    ],
    labels: &[
        "Yawning Portal \u{2014} You gain 1 life.",
        "Dungeon Level \u{2014} Scry 1.",
        "Goblin Bazaar \u{2014} Create a Treasure token.",
        "Twisted Caverns \u{2014} Target creature can't attack until your next turn.",
        "Lost Level \u{2014} Scry 2.",
        "Runestone Caverns \u{2014} Exile the top two cards of your library. You may play them.",
        "Muiral's Graveyard \u{2014} Create two 1/1 black Skeleton creature tokens.",
        "Deep Mines \u{2014} Scry 3.",
        "Mad Wizard's Lair \u{2014} Draw three cards and reveal them. You may cast one of them without paying its mana cost.",
    ],
    ..CardDef::BLANK
};

pub static EXTRA: &[&CardDef] = &[&SKELETON, &tokens::TREASURE];
