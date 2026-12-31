use cantrip_api::*;
use cantrip_mechanics::replacements;
use cantrip_oracle as oracle;

/// "You can't lose the game this turn and your opponents can't win the game this turn. Until end of turn, damage that would reduce your
/// life total to less than 1 reduces it to 1 instead." (CR 101.2, 104.2b, 611.2a, 614.1a.)
fn you_cant_lose_and_opponents_cant_win(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let opponents: Vec<PlayerId> = g.state().opponents(you).collect();
    instruction(g, |g| {
        g.add_player_effect(you, item.object, EffectKind::CantLoseGame(you), Duration::EndOfTurn);
        for &opponent in &opponents {
            g.add_player_effect(you, item.object, EffectKind::CantWinGame(opponent), Duration::EndOfTurn);
        }
    });
    g.end_sentence();
    replacements::make_replacement_this_turn(g, item)
}

pub static CARD: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::SplitSecond]),
    spell: spell(&[], you_cant_lose_and_opponents_cant_win),
    granted_replacements: &[granted_replacement(
        ReplacementKind::LifeChange,
        |q, asker, _, proposal| replacements::damage_would_reduce_your_life_below::<1>(q, asker, proposal),
        |q, asker, _, proposal| replacements::reduces_your_life_to::<1>(q, asker, proposal),
        "damage reduces your life total to 1 instead",
    )
    .text("Until end of turn, damage that would reduce your life total to less than 1 reduces it to 1 instead.")],
    ..oracle::ANGELS_GRACE
};
