use cantrip_api::*;
use cantrip_mechanics::{copy, delayed, effects, tokens, triggers};
use cantrip_oracle as oracle;

/// The Illusion token of the second ability (CR 111.3), with its own triggered ability.
static ILLUSION: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Blue)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(2),
    abilities: &[triggered(
        when(EventMask::BECAME_TARGET, triggers::this_becomes_the_target_of_a_spell),
        effects::sacrifice_self,
        "When this token becomes the target of a spell, sacrifice it.",
    )],
    text: "When this token becomes the target of a spell, sacrifice it.",
    ..token!(Illusion)
};

/// "Whenever one or more creatures you control deal combat damage to a player this turn, ..." (CR 603.7): a delayed triggered
/// ability for the rest of the turn, which goes on though Jace has left the battlefield (CR 603.7e).
fn watch_your_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    delayed::this_turn(g, item, item.object);
    Ok(())
}

fn create_an_illusion(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &ILLUSION, 1)?;
    Ok(())
}

/// "Create two tokens that are copies of Jace, except they're not legendary" (CR 707.2, 707.9b): Jace as he last existed on the
/// battlefield if the cost was his last loyalty (CR 608.2h). Each enters with his printed loyalty (CR 306.5b).
fn create_two_copies(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    copy::create_token_copies_of_it(g, item, 2, |_, values| values.nonlegendary())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            loyalty(1),
            watch_your_creatures,
            "+1: Whenever one or more creatures you control deal combat damage to a player this turn, draw a card, then discard a card.",
        ),
        ability(
            loyalty(-2),
            create_an_illusion,
            "\u{2212}2: Create a 2/2 blue Illusion creature token with \"When this token becomes the target of a spell, sacrifice it.\"",
        ),
        ability(loyalty(-5), create_two_copies, "\u{2212}5: Create two tokens that are copies of Jace, except they're not legendary."),
    ],
    // Once for each player dealt combat damage at a time, however many creatures dealt it (CR 603.2c).
    delayed: &[triggered(
        when_asked(EventMask::DAMAGE, triggers::creature_you_control_deals_combat_damage_to_player),
        effects::loot,
        "Whenever one or more creatures you control deal combat damage to a player this turn, draw a card, then discard a card.",
    )
    .sums_per_subject()],
    ..oracle::JACE_CUNNING_CASTAWAY
};

pub static EXTRA: &[&CardDef] = &[&ILLUSION];
