use cantrip_api::*;
use cantrip_mechanics::{effects, protection, targets, tokens};
use cantrip_oracle as oracle;

/// "Another target player" (CR 115.3): any player but the one chosen as the first target.
fn another_player(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Player(_)) && !q.chosen_targets().contains(&t)
}

/// The 4/4 colorless Robot artifact creature token with "This token can't block."
pub static ROBOT: CardDef = CardDef {
    types: TypeSet::of(&[CardType::Artifact, CardType::Creature]),
    power: Some(4),
    toughness: Some(4),
    keywords: Keywords::of(&[Keyword::CantBlock]),
    text: "This token can't block.",
    ..token!(Robot)
};

/// "Target player draws a card. Another target player creates a 4/4 colorless Robot artifact creature token": each half is done for its
/// own player while that player is still a legal target (CR 608.2b).
fn one_draws_another_gets_a_robot(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_player_draws(g, item, 0, 1);
    g.end_sentence();
    if let Some(player) = targets::player(g, item, 1) {
        tokens::create(g, player, &ROBOT, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[protection::from_subtype::<{ Subtype::Robot as u16 }>("Protection from Robots")],
    abilities: &[ability(
        cost("{U}, {T}"),
        one_draws_another_gets_a_robot,
        "Field Reprogramming \u{2014} {U}, {T}: Target player draws a card. Another target player creates a 4/4 colorless Robot artifact creature token with \"This token can't block.\"",
    )
    .targets(&[targets::PLAYER, target(another_player)])],
    ..oracle::CYBERNETICA_DATASMITH
};

pub static EXTRA: &[&CardDef] = &[&ROBOT];
