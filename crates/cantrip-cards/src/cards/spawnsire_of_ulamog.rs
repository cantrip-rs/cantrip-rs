use cantrip_api::*;
use cantrip_mechanics::triggers::annihilator;
use cantrip_mechanics::{choose, tokens};
use cantrip_oracle as oracle;

/// "Cast any number of Eldrazi spells from among cards you own outside the game without paying their mana costs" (CR 400.11b, 608.2g,
/// 118.9): one after another in the order the player picks, each while this resolves, so no timing of its type matters. Whether it
/// is an Eldrazi spell is judged of the spell it would be (CR 601.3e), so an Eldrazi card of any card type counts, and the word is
/// read through this creature's text (CR 612.2). A land card is no spell and is never offered (CR 305.9).
fn cast_eldrazi_spells_from_outside_the_game(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let outside = g.outside_the_game(you);
    let eldrazi = g.words(item.object).subtype(Subtype::Eldrazi);
    let free = CastTerms { instead: Some(ManaCost::ZERO), ..CastTerms::default() };
    choose::cast_up_to_among(g, you, item.object, Purpose::CastFree, &outside, usize::MAX, free, |g, card, w| g.chars_as_cast(card, w.way, you).has_subtype(eldrazi))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        annihilator::<1>("Annihilator 1 (Whenever this creature attacks, defending player sacrifices a permanent of their choice.)"),
        ability(
            cost("{4}"),
            tokens::create_eldrazi_spawns::<2>,
            "{4}: Create two 0/1 colorless Eldrazi Spawn creature tokens. They have \"Sacrifice this token: Add {C}.\"",
        ),
        ability(
            cost("{20}"),
            cast_eldrazi_spells_from_outside_the_game,
            "{20}: Cast any number of Eldrazi spells from among cards you own outside the game without paying their mana costs.",
        ),
    ],
    ..oracle::SPAWNSIRE_OF_ULAMOG
};
