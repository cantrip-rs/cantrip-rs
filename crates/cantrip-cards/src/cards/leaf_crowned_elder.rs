use cantrip_api::*;
use cantrip_mechanics::{kinship, play_during_resolution, triggers};
use cantrip_oracle as oracle;

const PLAY: Question = Question::new(
    "PlayRevealed",
    "play the revealed card without paying its mana cost?",
    "",
    "Play it",
    "Don't",
);

/// "Kinship — At the beginning of your upkeep, you may look at the top card of your library. If it shares a creature type with
/// this creature, you may reveal it. If you do, you may play that card without paying its mana cost." (CR 305.1, 601.3, 118.9,
/// 608.2g): played as the ability resolves, from the top of the library, a land as a land play (a card that isn't played stays
/// there). X is 0 and no other alternative cost may be paid (the ruling).
fn kinship_play(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(card) = kinship::revealed(g, item)? {
        let you = item.controller;
        let terms = CastTerms { instead: Some(ManaCost::ZERO), caster: Some(you), ..CastTerms::default() };
        play_during_resolution::may_play(g, you, card, terms, true, Purpose::Ask(&PLAY))?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        kinship_play,
        "Kinship \u{2014} At the beginning of your upkeep, you may look at the top card of your library. If it shares a creature type with this creature, you may reveal it. If you do, you may play that card without paying its mana cost.",
    )],
    ..oracle::LEAF_CROWNED_ELDER
};
