use cantrip_api::*;
use cantrip_mechanics::{destroy_target, effects, select, targets, tokens};
use cantrip_oracle as oracle;

/// The 1/1 colorless Construct artifact creature token with defender (CR 111.4, 702.3).
pub static CONSTRUCT_TOKEN: CardDef = CardDef { keywords: Keywords::of(&[Keyword::Defender]), text: "Defender", ..tokens::CONSTRUCT_1_1 };

fn create_a_construct(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &CONSTRUCT_TOKEN, 1)?;
    Ok(())
}

/// "−1: You may sacrifice an artifact. If you do, destroy target artifact or creature." The target is chosen as the ability is
/// activated, the sacrifice as it resolves (CR 608.2d); the target itself may be the artifact sacrificed.
fn sacrifice_to_destroy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !effects::may_sacrifice(g, item.controller, item.object, select::artifact_cards(select::up_to(1)))?.is_empty() {
        destroy_target(g, item, 0);
    }
    Ok(())
}

/// "Target artifact card in a graveyard or artifact on the battlefield": a card in any player's graveyard, or any artifact permanent.
fn artifact_card_or_artifact(q: &dyn Query, _: &Asker, t: Target) -> bool {
    targets::card_in_graveyard(q, t, &[CardType::Artifact])
        || matches!(t, Target::Object(id) if targets::permanent(q, id) && q.chars(id).is(CardType::Artifact))
}

/// "−6: ... Create three tokens that are copies of it." (CR 707.2): copies of the artifact as it is on the battlefield or in the graveyard.
fn three_copies(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(artifact) = targets::object(g, item, 0) {
        g.create_token_copies(artifact, item.controller, 3)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), create_a_construct, "+1: Create a 1/1 colorless Construct artifact creature token with defender."),
        ability(loyalty(-1), sacrifice_to_destroy, "\u{2212}1: You may sacrifice an artifact. If you do, destroy target artifact or creature.").targets(&[targets::ARTIFACT_OR_CREATURE]),
        ability(loyalty(-6), three_copies, "\u{2212}6: Choose target artifact card in a graveyard or artifact on the battlefield. Create three tokens that are copies of it.")
            .targets(&[target(artifact_card_or_artifact)]),
    ],
    ..oracle::DARETTI_INGENIOUS_ICONOCLAST
};

pub static EXTRA: &[&CardDef] = &[&CONSTRUCT_TOKEN];
