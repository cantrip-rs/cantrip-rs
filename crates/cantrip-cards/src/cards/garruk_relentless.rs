use cantrip_api::*;
use cantrip_mechanics::{creature_cards_in_graveyard, effects, fight, library, sacrifice_one_of, select, targets, tokens};
use cantrip_oracle as oracle;

/// "When Garruk has two or fewer loyalty counters on him" (CR 603.8): a state trigger, which doesn't trigger again while it is on the
/// stack.
fn two_or_fewer_loyalty_counters(q: &dyn Query, asker: &Asker) -> bool {
    q.obj(asker.source).counters(CounterKind::Loyalty) <= 2
}

/// "0: Garruk deals 3 damage to target creature. That creature deals damage equal to its power to him." (CR 120.3c): its power once
/// it has been dealt the damage. Damage is dealt only to a Garruk that is still there.
fn deal_three_and_be_bitten(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.damage(item.object, Target::Object(creature), 3);
    g.end_sentence();
    if g.is_on_battlefield(item.object) {
        fight::bite(g, creature, item.object);
    }
    Ok(())
}

// --- Garruk, the Veil-Cursed ---------------------------------------------------------------------------------------

/// The 1/1 black Wolf creature token with deathtouch (CR 111.4).
pub static WOLF_DEATHTOUCH: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Black)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    keywords: Keywords::of(&[Keyword::Deathtouch]),
    text: "Deathtouch",
    ..token!(Wolf)
};

fn create_a_deathtouch_wolf(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &WOLF_DEATHTOUCH, 1)?;
    Ok(())
}

/// "−1: Sacrifice a creature. If you do, search your library for a creature card, reveal it, put it into your hand, then shuffle."
/// (CR 701.21a, 701.23): no choice whether to sacrifice, and no search with nothing sacrificed.
fn sacrifice_and_search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let creatures: Vec<ObjectId> = g.permanents_of(you).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    if sacrifice_one_of(g, you, item.object, 1, creatures)?.is_empty() {
        return Ok(());
    }
    g.end_sentence();
    library::find_to_hand(g, you, item.object, select::CREATURE_CARD, true)?;
    Ok(())
}

/// "−3: Creatures you control gain trample and get +X/+X until end of turn, where X is the number of creature cards in your
/// graveyard." (CR 608.2h, 611.2c): X and the creatures are fixed as it resolves.
fn trample_and_plus_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = creature_cards_in_graveyard(g, item.controller) as i32;
    effects::pump_and_trample_creatures_you_control(g, item, x, x);
    Ok(())
}

pub static BACK: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), create_a_deathtouch_wolf, "+1: Create a 1/1 black Wolf creature token with deathtouch."),
        ability(
            loyalty(-1),
            sacrifice_and_search,
            "\u{2212}1: Sacrifice a creature. If you do, search your library for a creature card, reveal it, put it into your hand, then shuffle.",
        ),
        ability(
            loyalty(-3),
            trample_and_plus_x,
            "\u{2212}3: Creatures you control gain trample and get +X/+X until end of turn, where X is the number of creature cards in your graveyard.",
        ),
    ],
    ..oracle::GARRUK_THE_VEIL_CURSED
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        state_triggered(two_or_fewer_loyalty_counters, effects::transform_self, "When Garruk has two or fewer loyalty counters on him, transform him."),
        ability(
            loyalty(0),
            deal_three_and_be_bitten,
            "0: Garruk deals 3 damage to target creature. That creature deals damage equal to its power to him.",
        )
        .targets(&[targets::CREATURE]),
        ability(loyalty(0), tokens::create_a_wolf, "0: Create a 2/2 green Wolf creature token."),
    ],
    back: Some(&BACK),
    ..oracle::GARRUK_RELENTLESS
};

pub static EXTRA: &[&CardDef] = &[&tokens::WOLF, &WOLF_DEATHTOUCH];
