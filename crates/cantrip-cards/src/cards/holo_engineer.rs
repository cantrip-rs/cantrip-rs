use cantrip_api::*;
use cantrip_mechanics::replacements::{become_tokens, tokens_under_your_control};
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, create a 3/3 colorless Illusion artifact creature token." (CR 603.6a, 111.1).
fn illusion(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::ILLUSION_3_3_ARTIFACT, 1)?;
    Ok(())
}

/// "... that many 3/3 colorless Illusion artifact creature tokens are created instead": the same count, of a token that
/// is no copy of anything, but what Holo-Engineer's text says now (CR 612.4, 612.2a: Artificial Evolution's Goblin).
fn illusions_instead(q: &dyn Query, me: &Asker, p: &mut Proposal) {
    if let Proposal::TokenCreation(t) = p {
        become_tokens(q, me, t, &tokens::ILLUSION_3_3_ARTIFACT);
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        illusion,
        "When this creature enters, create a 3/3 colorless Illusion artifact creature token.",
    )],
    replacements: &[replacement(
        ReplacementKind::TokenCreation,
        tokens_under_your_control,
        illusions_instead,
        "creates 3/3 colorless Illusion artifact creature tokens instead",
    )],
    ..oracle::HOLO_ENGINEER
};

pub static EXTRA: &[&CardDef] = &[&tokens::ILLUSION_3_3_ARTIFACT];
