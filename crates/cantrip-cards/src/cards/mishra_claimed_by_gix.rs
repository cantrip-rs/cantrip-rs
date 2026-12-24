use cantrip_api::*;
use cantrip_mechanics::{attacking_creatures, effects, meld, targets, tokens, triggers};
use cantrip_oracle as oracle;

const DRAGON_ENGINE: &str = "Phyrexian Dragon Engine";

/// "Each opponent loses X life and you gain X life, where X is the number of attacking creatures." (CR 608.2h, 119.3): every
/// attacking creature as the ability resolves, not those that have left combat since. "If Mishra, Claimed by Gix and a creature
/// named Phyrexian Dragon Engine are attacking, and you both own and control them, exile them, then meld them into Mishra, Lost
/// to Phyrexia. It enters tapped and attacking." (CR 701.42a, 508.4): asked once the life has changed (CR 608.2c), no intervening
/// "if" (CR 603.4), so the life is lost whatever the answer.
fn drain_then_meld(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (you, mishra) = (item.controller, item.object);
    let x = attacking_creatures(g) as i32;
    instruction(g, |g| {
        g.each_opponent_loses_life(you, x);
        g.gain_life(you, x);
    });
    g.end_sentence();
    let engines: Vec<ObjectId> = meld::counterparts(g, you, DRAGON_ENGINE).into_iter().filter(|&id| g.is_attacking(id)).collect();
    if engines.is_empty() || !g.is_on_battlefield(mishra) || !g.is_attacking(mishra) || !meld::own_and_control(g, you, mishra) {
        return Ok(());
    }
    meld::exile_one_of_then_meld(g, item, engines, DRAGON_ENGINE, true)
}

/// "Target artifact or planeswalker" (CR 115.1), whoever controls it.
fn artifact_or_planeswalker(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if q.is_on_battlefield(id) && (q.chars(id).is(CardType::Artifact) || q.chars(id).is(CardType::Planeswalker)))
}

/// "Create two tapped Powerstone tokens." (CR 111.10h): both at once.
fn two_tapped_powerstones(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_by_rule(g, item.controller, &tokens::POWERSTONE, 2, true)?;
    Ok(())
}

/// "Choose three" different modes (CR 700.2d), carried out in the printed order (CR 608.2c), each with its own target.
/// "Creatures you don't control" are the creatures your opponents control: every other player is one (CR 102.2).
static MODAL: ModalDef = modes(&[
    mode(effects::target_player_discards::<2>, "Target opponent discards two cards.").targets(&[targets::OPPONENT]),
    mode(effects::damage_first_target::<3>, "Mishra deals 3 damage to any target.").targets(&[targets::ANY]),
    mode(effects::destroy_first_target, "Destroy target artifact or planeswalker.").targets(&[target(artifact_or_planeswalker)]),
    mode(
        effects::creatures_you_control_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::Menace, Keyword::Trample]).0 }>,
        "Creatures you control gain menace and trample until end of turn.",
    ),
    mode(effects::creatures_your_opponents_control_get::<-1, -1>, "Creatures you don't control get -1/-1 until end of turn."),
    mode(two_tapped_powerstones, "Create two tapped Powerstone tokens."),
])
.choose(3, 3);

/// The meld card of Mishra, Claimed by Gix and Phyrexian Dragon Engine (CR 713.1a): a combined back face, which has no
/// characteristics outside the melded permanent (CR 713.1b).
pub static LOST_TO_PHYREXIA: CardDef = CardDef {
    abilities: &[modal_triggered(
        triggers::THIS_ENTERS_OR_ATTACKS,
        &MODAL,
        "Whenever Mishra enters or attacks, choose three \u{2014}\n\u{2022} Target opponent discards two cards.\n\u{2022} Mishra deals 3 damage to any target.\n\u{2022} Destroy target artifact or planeswalker.\n\u{2022} Creatures you control gain menace and trample until end of turn.\n\u{2022} Creatures you don't control get -1/-1 until end of turn.\n\u{2022} Create two tapped Powerstone tokens.",
    )],
    ..oracle::MISHRA_LOST_TO_PHYREXIA
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_ATTACK,
        drain_then_meld,
        "Whenever you attack, each opponent loses X life and you gain X life, where X is the number of attacking creatures. If Mishra, Claimed by Gix and a creature named Phyrexian Dragon Engine are attacking, and you both own and control them, exile them, then meld them into Mishra, Lost to Phyrexia. It enters tapped and attacking.",
    )],
    meld: Some(Meld { with: DRAGON_ENGINE, into: &LOST_TO_PHYREXIA }),
    ..oracle::MISHRA_CLAIMED_BY_GIX
};

pub static EXTRA: &[&CardDef] = &[&tokens::POWERSTONE];
