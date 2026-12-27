use cantrip_api::*;
use cantrip_mechanics::{first_draw_reveal, tokens, triggers};
use cantrip_oracle as oracle;

/// Cherubael, the legendary 4/4 black Demon creature token with flying (CR 111.4, 205.4a).
static CHERUBAEL: CardDef = CardDef {
    name: "Cherubael",
    has_cost: false,
    colors: Some(ColorSet::of(Color::Black)),
    types: TypeSet::of(&[CardType::Creature]),
    subtypes: SubtypeSet::of(&[Subtype::Demon]),
    supertypes: Supertypes { basic: false, legendary: true, snow: false, world: false },
    power: Some(4),
    toughness: Some(4),
    keywords: Keywords::of(&[Keyword::Flying]),
    text: "Flying",
    ..CardDef::BLANK
};

pub static EXTRA: &[&CardDef] = &[&CHERUBAEL];

/// "Create Cherubael", whether or not the card revealed is still in the hand (the ruling of 2022-10-07).
fn create_cherubael(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &CHERUBAEL, 1)?;
    Ok(())
}

/// "Investigate that many times" (CR 701.16a): as many as the damage dealt.
fn investigate_that_many_times(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    for _ in 0..item.matched_damage_amount() {
        tokens::investigate(g, item.controller)?;
    }
    Ok(())
}

/// "You may reveal the first card you draw each turn as you draw it" is `PlayRule::MayRevealFirstDraw`: asked during the draw, with
/// nothing on the stack.
pub static CARD: CardDef = CardDef {
    play_rules: &[PlayRule::MayRevealFirstDraw],
    abilities: &[
        triggered(
            first_draw_reveal::YOU_REVEAL_AN_INSTANT_OR_SORCERY_CARD_THIS_WAY,
            create_cherubael,
            "Whenever you reveal an instant or sorcery card this way, create Cherubael, a legendary 4/4 black Demon creature token with flying.",
        ),
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            investigate_that_many_times,
            "Whenever Inquisitor Eisenhorn deals combat damage to a player, investigate that many times. (To investigate, create a Clue token. It's an artifact with \"{2}, Sacrifice this token: Draw a card.\")",
        )
        .damage_amount(),
    ],
    ..oracle::INQUISITOR_EISENHORN
};
